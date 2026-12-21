use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+WellKnownAccount")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "WellKnownAccount", feature = "System+Security+Principal+WellKnownAccount")]
    class WellKnownAccount: __il::Il2CppObject {
        fields {
            pub _WellKnownValue_k__BackingField: crate::System::Security::Principal::WellKnownSidType,
            pub _IsAbsolute_k__BackingField: bool,
            pub _Sid_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Rid_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _SddlForm_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn LookupByName(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Principal::WellKnownAccount>;
            static fn LookupBySddlForm(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Principal::WellKnownAccount>;
            static fn LookupBySid(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Security::Principal::WellKnownAccount>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsAbsolute() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SddlForm() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Sid() -> __il::Gc<__il::Il2CppString>;
            inst fn set_IsAbsolute(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Rid(value: __il::Gc<__il::Il2CppString>);
            inst fn set_SddlForm(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Sid(value: __il::Gc<__il::Il2CppString>);
            inst fn set_WellKnownValue(value: crate::System::Security::Principal::WellKnownSidType);
        }
    }
}
