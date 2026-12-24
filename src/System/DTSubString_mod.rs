use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DTSubString")]
cordl_type! {
    #[il2cpp("System", "DTSubString", feature = "System+DTSubString")]
    struct DTSubString {
        fields {
            pub s: crate::System::ReadOnlySpan_1<__il::Il2CppChar>,
            pub index: i32,
            pub length: i32,
            pub _cordl_type: crate::System::DTSubStringType,
            pub value: i32,
        }
        methods {
            inst fn get_Item(relativeIndex: i32) -> __il::Il2CppChar;
        }
    }
}
