use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DiffieHellmanUtility")]
cordl_type! {
    #[il2cpp("", "DiffieHellmanUtility", feature = "DiffieHellmanUtility")]
    class DiffieHellmanUtility: __il::Il2CppObject {
        consts {
            kMaxDiffieHellmanPublicKeyLength: i32 = 2048i32;
            kMaxElipticalCurvePublicKeyLength: i32 = 256i32;
        }
        types {
            #[cfg(feature = "DiffieHellmanUtility+DiffieHellmanKeyPair")]
            pub DiffieHellmanKeyPair = crate::GlobalNamespace::DiffieHellmanUtility_DiffieHellmanKeyPair;
            #[cfg(feature = "DiffieHellmanUtility+ElipticalCurveKeyPair")]
            pub ElipticalCurveKeyPair = crate::GlobalNamespace::DiffieHellmanUtility_ElipticalCurveKeyPair;
            #[cfg(feature = "DiffieHellmanUtility+KeyType")]
            pub KeyType = crate::GlobalNamespace::DiffieHellmanUtility_KeyType;
            #[cfg(feature = "DiffieHellmanUtility+OperationTimer")]
            pub OperationTimer = crate::GlobalNamespace::DiffieHellmanUtility_OperationTimer;
        }
        methods {
            static fn GenerateDiffieHellmanKeys() -> __il::Gc<crate::GlobalNamespace::DiffieHellmanUtility_DiffieHellmanKeyPair>;
            static fn GenerateElipticalCurveKeys() -> __il::Gc<crate::GlobalNamespace::DiffieHellmanUtility_ElipticalCurveKeyPair>;
            static fn GenerateKeys(keyType: crate::GlobalNamespace::DiffieHellmanUtility_KeyType) -> __il::Gc<crate::GlobalNamespace::IDiffieHellmanKeyPair>;
            static fn GenerateKeysAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, cancellationToken: crate::System::Threading::CancellationToken, keyType: crate::GlobalNamespace::DiffieHellmanUtility_KeyType) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::IDiffieHellmanKeyPair>>>;
            static fn GetPreMasterSecret_DHBasicAgreement0(dhBasicAgreement: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::DHBasicAgreement>, clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetPreMasterSecret";
            static fn GetPreMasterSecret_ECDHBasicAgreement1(ecdhBasicAgreement: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::ECDHBasicAgreement>, clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetPreMasterSecret";
        }
    }
}
#[cfg(feature = "cordl_class_DiffieHellmanUtility+DiffieHellmanKeyPair")]
cordl_type! {
    #[il2cpp("", "DiffieHellmanUtility/DiffieHellmanKeyPair", feature = "DiffieHellmanUtility+DiffieHellmanKeyPair")]
    class DiffieHellmanUtility_DiffieHellmanKeyPair: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IDiffieHellmanKeyPair,
        }
        fields {
            pub _dhBasicAgreement: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::DHBasicAgreement>,
            pub _publicKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetPreMasterSecret(clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetPreMasterSecretAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            ctor fn New(privateKeyParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>, publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(privateKeyParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPrivateKeyParameters>, publicKey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_publicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_DiffieHellmanUtility+ElipticalCurveKeyPair")]
cordl_type! {
    #[il2cpp("", "DiffieHellmanUtility/ElipticalCurveKeyPair", feature = "DiffieHellmanUtility+ElipticalCurveKeyPair")]
    class DiffieHellmanUtility_ElipticalCurveKeyPair: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IDiffieHellmanKeyPair,
        }
        fields {
            pub _ecdhBasicAgreement: __il::Gc<crate::Org::BouncyCastle::Crypto::Agreement::ECDHBasicAgreement>,
            pub _publicKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetPreMasterSecret(clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetPreMasterSecretAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, clientPublicKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<u8>>>>;
            ctor fn New(privateKeyParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, publicKey: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(privateKeyParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPrivateKeyParameters>, publicKey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_publicKey() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_DiffieHellmanUtility+KeyType")]
cordl_type! {
    #[il2cpp("", "DiffieHellmanUtility/KeyType")]
    enum DiffieHellmanUtility_KeyType: i32 {
        DiffieHellman = 0i32,
        ElipticalCurve = 1i32,
    }
}
#[cfg(feature = "cordl_class_DiffieHellmanUtility+OperationTimer")]
cordl_type! {
    #[il2cpp("", "DiffieHellmanUtility/OperationTimer", feature = "DiffieHellmanUtility+OperationTimer")]
    class DiffieHellmanUtility_OperationTimer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _stopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>,
            pub _operationName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(operationName: __il::Gc<__il::Il2CppString>);
            static fn Time(operation: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::DiffieHellmanUtility_OperationTimer>;
            inst fn _ctor(operationName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
