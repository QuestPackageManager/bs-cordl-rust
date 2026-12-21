use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ObsoleteAttribute")]
cordl_type! {
    #[il2cpp("System", "ObsoleteAttribute", feature = "System+ObsoleteAttribute")]
    class ObsoleteAttribute: crate::System::Attribute {
        fields {
            pub _message: __il::Gc<__il::Il2CppString>,
            pub _error: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool2(message: __il::Gc<__il::Il2CppString>, error: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool2(message: __il::Gc<__il::Il2CppString>, error: bool) = ".ctor";
            inst fn get_IsError() -> bool;
            inst fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
