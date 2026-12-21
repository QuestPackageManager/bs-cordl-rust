use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+VmpcMac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "VmpcMac", feature = "Org+BouncyCastle+Crypto+Macs+VmpcMac")]
    class VmpcMac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub g: u8,
            pub n: u8,
            pub P: __il::Gc<__il::Il2CppArray<u8>>,
            pub s: u8,
            pub T: __il::Gc<__il::Il2CppArray<u8>>,
            pub workingIV: __il::Gc<__il::Il2CppArray<u8>>,
            pub workingKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub x1: u8,
            pub x2: u8,
            pub x3: u8,
            pub x4: u8,
        }
        methods {
            virtual(17) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            virtual(11) fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(13) fn GetMacSize() -> i32;
            virtual(14) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(15) fn Reset();
            virtual(16) fn Update(input: u8);
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn initKey(keyBytes: __il::Gc<__il::Il2CppArray<u8>>, ivBytes: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
