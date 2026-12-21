use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+Oid")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "Oid", feature = "System+Security+Cryptography+Oid")]
    class Oid: __il::Il2CppObject {
        fields {
            pub _value: __il::Gc<__il::Il2CppString>,
            pub _friendlyName: __il::Gc<__il::Il2CppString>,
            pub _group: crate::System::Security::Cryptography::OidGroup,
        }
        methods {
            static fn FromOidValue(oidValue: __il::Gc<__il::Il2CppString>, group: crate::System::Security::Cryptography::OidGroup) -> __il::Gc<crate::System::Security::Cryptography::Oid>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(oid: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(value: __il::Gc<__il::Il2CppString>, friendlyName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_OidGroup4(value: __il::Gc<__il::Il2CppString>, friendlyName: __il::Gc<__il::Il2CppString>, group: crate::System::Security::Cryptography::OidGroup);
            ctor fn New_Oid3(oid: __il::Gc<crate::System::Security::Cryptography::Oid>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(value: __il::Gc<__il::Il2CppString>, friendlyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_OidGroup4(value: __il::Gc<__il::Il2CppString>, friendlyName: __il::Gc<__il::Il2CppString>, group: crate::System::Security::Cryptography::OidGroup) = ".ctor";
            inst fn _ctor_Oid3(oid: __il::Gc<crate::System::Security::Cryptography::Oid>) = ".ctor";
            inst fn get_FriendlyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
