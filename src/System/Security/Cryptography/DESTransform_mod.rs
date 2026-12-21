use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+DESTransform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "DESTransform", feature = "System+Security+Cryptography+DESTransform")]
    class DESTransform: crate::Mono::Security::Cryptography::SymmetricTransform {
        fields {
            pub keySchedule: __il::Gc<__il::Il2CppArray<u8>>,
            pub byteBuff: __il::Gc<__il::Il2CppArray<u8>>,
            pub dwordBuff: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            static fn BSwap(byteBuff: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CipherFunct(r: u32, n: i32) -> u32;
            virtual(15) fn ECB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GetStrongKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(symmAlgo: __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Permutation(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, permTab: __il::Gc<__il::Il2CppArray<u32>>, preSwap: bool);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SetKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(symmAlgo: __il::Gc<crate::System::Security::Cryptography::SymmetricAlgorithm>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
