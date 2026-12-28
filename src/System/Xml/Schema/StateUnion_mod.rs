use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+StateUnion")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "StateUnion", feature = "System+Xml+Schema+StateUnion")]
    struct StateUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn State, set_State: i32 = 0x0;
            safe fn AllElementsRequired, set_AllElementsRequired: i32 = 0x0;
            safe fn CurPosIndex, set_CurPosIndex: i32 = 0x0;
            safe fn NumberOfRunningPos, set_NumberOfRunningPos: i32 = 0x0;
        }
    }
}
