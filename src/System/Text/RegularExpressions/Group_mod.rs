use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Group")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Group", feature = "System+Text+RegularExpressions+Group")]
    class Group: crate::System::Text::RegularExpressions::Capture {
        fields {
            pub _caps: __il::Gc<__il::Il2CppArray<i32>>,
            pub _capcount: i32,
            pub _capcoll: __il::Gc<crate::System::Text::RegularExpressions::CaptureCollection>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_1();
            ctor fn New_Il2CppString_Il2CppArray_i32_Il2CppString0(text: __il::Gc<__il::Il2CppString>, caps: __il::Gc<__il::Il2CppArray<i32>>, capcount: i32, name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_Il2CppString0(text: __il::Gc<__il::Il2CppString>, caps: __il::Gc<__il::Il2CppArray<i32>>, capcount: i32, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Success() -> bool;
        }
    }
}
