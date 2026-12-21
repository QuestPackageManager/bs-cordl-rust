use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ElementProperties")]
cordl_type! {
    #[il2cpp("System.Xml", "ElementProperties")]
    enum ElementProperties: u32 {
        BLOCK_WS = 64u32,
        BOOL_PARENT = 2u32,
        DEFAULT = 0u32,
        EMPTY = 8u32,
        HAS_NS = 128u32,
        HEAD = 32u32,
        NAME_PARENT = 4u32,
        NO_ENTITIES = 16u32,
        URI_PARENT = 1u32,
    }
}
