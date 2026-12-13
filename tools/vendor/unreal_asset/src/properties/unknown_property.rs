//! Unknown property

use unreal_asset_proc_macro::FNameContainer;

use crate::error::Error;
use crate::impl_property_data_trait;
use crate::optional_guid;
use crate::optional_guid_write;
use crate::properties::PropertyTrait;
use crate::reader::{archive_reader::ArchiveReader, archive_writer::ArchiveWriter};
use crate::types::{fname::FName, Guid};
use crate::unversioned::ancestry::Ancestry;

/// Unknown property
///
/// This gets created when an unknown property was encountered while deserializing
#[derive(FNameContainer, Debug, Hash, Clone, PartialEq, Eq)]
pub struct UnknownProperty {
    /// Name
    pub name: FName,
    /// Property ancestry
    pub ancestry: Ancestry,
    /// Property guid
    pub property_guid: Option<Guid>,
    /// Property duplication index
    pub duplication_index: i32,
    /// Raw data
    pub value: Vec<u8>,
    /// Serialized type
    pub serialized_type: FName,
}
impl_property_data_trait!(UnknownProperty);

impl UnknownProperty {
    /// Read an `UnknownProperty` from an asset
    pub fn new<Reader: ArchiveReader>(
        asset: &mut Reader,
        name: FName,
        ancestry: Ancestry,
        include_header: bool,
        length: i64,
        duplication_index: i32,
        serialized_type: FName,
    ) -> Result<Self, Error> {
        let property_guid = optional_guid!(asset, include_header);
        // Local patch: log unknown properties (diagnostics for desync hunting)
        // and reject implausible lengths instead of capacity-overflow panic.
        if std::env::var_os("UADUMP_UNKNOWN_LOG").is_some() {
            eprintln!(
                "UNKNOWN_PROPERTY name={} type={} length={} ancestry={:?}",
                name.get_content(),
                serialized_type.get_content(),
                length,
                ancestry.ancestry.iter().map(|f| f.get_content()).collect::<Vec<_>>()
            );
        }
        if !(0..=64 * 1024 * 1024).contains(&length) {
            return Err(Error::invalid_file(format!(
                "UnknownProperty implausible length {} for {}:{}",
                length,
                name.get_content(),
                serialized_type.get_content()
            )));
        }
        let mut value = vec![0u8; length as usize];
        asset.read_exact(&mut value)?;

        Ok(UnknownProperty {
            name,
            ancestry,
            property_guid,
            duplication_index,
            value,
            serialized_type,
        })
    }
}

impl PropertyTrait for UnknownProperty {
    fn write<Writer: ArchiveWriter>(
        &self,
        asset: &mut Writer,
        include_header: bool,
    ) -> Result<usize, Error> {
        optional_guid_write!(self, asset, include_header);
        asset.write_all(&self.value)?;
        Ok(self.value.len())
    }
}
