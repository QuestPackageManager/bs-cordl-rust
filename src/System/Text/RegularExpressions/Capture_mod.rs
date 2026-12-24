use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Capture")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Capture", feature = "System+Text+RegularExpressions+Capture")]
    class Capture: __il::Il2CppObject {
        fields {
            pub _Index_k__BackingField: i32,
            pub _Length_k__BackingField: i32,
            pub _Text_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetLeftSubstring() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            inst fn GetRightSubstring() -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            ctor fn New_1();
            ctor fn New_Il2CppString_i32_i32_0(text: __il::Gc<__il::Il2CppString>, index: i32, length: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_0(text: __il::Gc<__il::Il2CppString>, index: i32, length: i32) = ".ctor";
            inst fn get_Index() -> i32;
            inst fn get_Length() -> i32;
            inst fn get_Text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Index(value: i32);
            inst fn set_Length(value: i32);
            inst fn set_Text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
