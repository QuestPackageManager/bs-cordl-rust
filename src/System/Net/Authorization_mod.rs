use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Authorization")]
cordl_type! {
    #[il2cpp("System.Net", "Authorization", feature = "System+Net+Authorization")]
    class Authorization: __il::Il2CppObject {
        fields {
            pub m_Message: __il::Gc<__il::Il2CppString>,
            pub m_Complete: bool,
            pub ModuleAuthenticationType: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString0(token: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool1(token: __il::Gc<__il::Il2CppString>, finished: bool);
            inst fn _ctor_Il2CppString0(token: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool1(token: __il::Gc<__il::Il2CppString>, finished: bool) = ".ctor";
            inst fn get_Complete() -> bool;
            inst fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
