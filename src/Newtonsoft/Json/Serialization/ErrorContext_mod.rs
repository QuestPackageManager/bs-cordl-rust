use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+ErrorContext")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "ErrorContext", feature = "Newtonsoft+Json+Serialization+ErrorContext")]
    class ErrorContext: __il::Il2CppObject {
        fields {
            pub _Traced_k__BackingField: bool,
            pub _Error_k__BackingField: __il::Gc<crate::System::Exception>,
            pub _OriginalObject_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _Member_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _Path_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Handled_k__BackingField: bool,
        }
        methods {
            ctor fn New(originalObject: __il::Gc<__il::Il2CppObject>, member: __il::Gc<__il::Il2CppObject>, path: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::System::Exception>);
            inst fn _ctor(originalObject: __il::Gc<__il::Il2CppObject>, member: __il::Gc<__il::Il2CppObject>, path: __il::Gc<__il::Il2CppString>, error: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn get_Error() -> __il::Gc<crate::System::Exception>;
            inst fn get_Handled() -> bool;
            inst fn get_Member() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_OriginalObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Traced() -> bool;
            inst fn set_Handled(value: bool);
            inst fn set_Traced(value: bool);
        }
    }
}
