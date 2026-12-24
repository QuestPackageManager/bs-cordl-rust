use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EncryptionUtility")]
cordl_type! {
    #[il2cpp("", "EncryptionUtility", feature = "EncryptionUtility")]
    class EncryptionUtility: __il::Il2CppObject {
        consts {
            kBlockSize: i32 = 16i32;
            kExtraSize: i32 = 62i32;
            kIvSize: i32 = 16i32;
            kKeySize: i32 = 32i32;
            kMacHashSize: i32 = 10i32;
            kMacKeySize: i32 = 64i32;
            kMasterKeySize: i32 = 48i32;
            kMaxPadding: i32 = 32i32;
            kRandomBlockSize: i32 = 32i32;
            kSequenceNumberSize: i32 = 4i32;
        }
        types {
            #[cfg(feature = "EncryptionUtility+EncryptionState")]
            pub EncryptionState = crate::GlobalNamespace::EncryptionUtility_EncryptionState;
            #[cfg(feature = "EncryptionUtility+IEncryptionState")]
            IEncryptionState = crate::GlobalNamespace::EncryptionUtility_IEncryptionState;
        }
        methods {
            static fn CreateEncryptionState(preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverSeed: __il::Gc<__il::Il2CppArray<u8>>, clientSeed: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) -> __il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>;
            static fn CreateEncryptionStateAsync(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverSeed: __il::Gc<__il::Il2CppArray<u8>>, clientSeed: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::EncryptionUtility_IEncryptionState>>>;
            static fn EncryptData(state: __il::Gc<crate::GlobalNamespace::EncryptionUtility_EncryptionState>, data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>, extraPrefixedData: i32);
            static fn FastCopyBlock(inArr: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outArr: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            static fn FastCopyMac(inArr: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, outArr: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            static fn IsValidLength(length: i32) -> bool;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            static fn TryDecryptData(state: __il::Gc<crate::GlobalNamespace::EncryptionUtility_EncryptionState>, data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_EncryptionUtility+EncryptionState")]
cordl_type! {
    #[il2cpp("", "EncryptionUtility/EncryptionState", feature = "EncryptionUtility+EncryptionState")]
    class EncryptionUtility_EncryptionState: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::EncryptionUtility_IEncryptionState,
            crate::System::IDisposable,
        }
        fields {
            pub _isValid: bool,
            pub _lastSentSequenceNum: i32,
            pub _hasReceivedSequenceNum: bool,
            pub _lastReceivedSequenceNum: u32,
            pub _receivedSequenceNumBuffer: __il::Gc<__il::Il2CppArray<bool>>,
            pub sendKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub receiveKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _sendMacKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _receiveMacKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _sendMacQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<__il::Gc<crate::Org::BouncyCastle::Crypto::Macs::HMac>>>,
            pub _receiveMacQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<__il::Gc<crate::Org::BouncyCastle::Crypto::Macs::HMac>>>,
        }
        consts {
            kReceivedSequencNumBufferLength: i32 = 64i32;
        }
        methods {
            inst fn ComputeReceiveMac(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ComputeSendMac(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Dispose();
            inst fn EncryptData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>, extraPrefixBytes: i32);
            inst fn GetNextSentSequenceNum() -> u32;
            inst fn IsValidSequenceNum(sequenceNum: u32) -> bool;
            static fn MakeSeed(baseSeed: __il::Gc<__il::Il2CppArray<u8>>, serverSeed: __il::Gc<__il::Il2CppArray<u8>>, clientSeed: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverSeed: __il::Gc<__il::Il2CppArray<u8>>, clientSeed: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool);
            static fn PRF(key: __il::Gc<__il::Il2CppArray<u8>>, seed: __il::Gc<__il::Il2CppArray<u8>>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn PRF_Hash(key: __il::Gc<__il::Il2CppArray<u8>>, seed: __il::Gc<__il::Il2CppArray<u8>>, length: __il::ByRefMut<i32>);
            inst fn PutSequenceNum(sequenceNum: u32) -> bool;
            inst fn TryDecryptData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(preMasterSecret: __il::Gc<__il::Il2CppArray<u8>>, serverSeed: __il::Gc<__il::Il2CppArray<u8>>, clientSeed: __il::Gc<__il::Il2CppArray<u8>>, isClient: bool) = ".ctor";
            inst fn get_isValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_EncryptionUtility+IEncryptionState")]
cordl_type! {
    #[il2cpp("", "EncryptionUtility/IEncryptionState", feature = "EncryptionUtility+IEncryptionState")]
    interface EncryptionUtility_IEncryptionState, contract = EncryptionUtility_IEncryptionState_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(1) fn EncryptData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>, extraPrefixBytes: i32);
            virtual(2) fn TryDecryptData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>) -> bool;
            virtual(0) fn get_isValid() -> bool;
        }
    }
}
