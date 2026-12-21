use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Cryptography+KeyPairPersistence")]
cordl_type! {
    #[il2cpp("Mono.Security.Cryptography", "KeyPairPersistence", feature = "Mono+Security+Cryptography+KeyPairPersistence")]
    class KeyPairPersistence: __il::Il2CppObject {
        fields {
            pub _params: __il::Gc<crate::System::Security::Cryptography::CspParameters>,
            pub _keyvalue: __il::Gc<__il::Il2CppString>,
            pub _filename: __il::Gc<__il::Il2CppString>,
            pub _container: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn CanSecure(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Copy(p: __il::Gc<crate::System::Security::Cryptography::CspParameters>) -> __il::Gc<crate::System::Security::Cryptography::CspParameters>;
            inst fn FromXml(xml: __il::Gc<__il::Il2CppString>);
            static fn IsMachineProtected(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsUserProtected(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Load() -> bool;
            ctor fn New_CspParameters0(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>);
            ctor fn New_Il2CppString1(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>, keyPair: __il::Gc<__il::Il2CppString>);
            static fn ProtectMachine(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ProtectUser(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Remove();
            inst fn Save();
            inst fn ToXml() -> __il::Gc<__il::Il2CppString>;
            static fn _CanSecure(root: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn _IsMachineProtected(path: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn _IsUserProtected(path: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn _ProtectMachine(path: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn _ProtectUser(path: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn _ctor_CspParameters0(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>) = ".ctor";
            inst fn _ctor_Il2CppString1(parameters: __il::Gc<crate::System::Security::Cryptography::CspParameters>, keyPair: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CanChange() -> bool;
            inst fn get_ContainerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Filename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyValue() -> __il::Gc<__il::Il2CppString>;
            static fn get_MachinePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UseDefaultKeyContainer() -> bool;
            inst fn get_UseMachineKeyStore() -> bool;
            static fn get_UserPath() -> __il::Gc<__il::Il2CppString>;
            inst fn set_KeyValue(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
