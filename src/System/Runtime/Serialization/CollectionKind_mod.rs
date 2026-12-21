use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CollectionKind")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CollectionKind")]
    enum CollectionKind: u8 {
        Array = 9u8,
        Collection = 7u8,
        Dictionary = 2u8,
        Enumerable = 8u8,
        GenericCollection = 4u8,
        GenericDictionary = 1u8,
        GenericEnumerable = 6u8,
        GenericList = 3u8,
        List = 5u8,
        None = 0u8,
    }
}
