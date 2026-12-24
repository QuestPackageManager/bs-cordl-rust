use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IDiffieHellmanKeyPair")]
cordl_type! {
    #[il2cpp("", "IDiffieHellmanKeyPair", feature = "IDiffieHellmanKeyPair")]
    interface IDiffieHellmanKeyPair, contract = IDiffieHellmanKeyPair_Methods {
        methods {
            virtual(2) fn GetPreMasterSecret(clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn GetPreMasterSecretAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            virtual(0) fn get_publicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
