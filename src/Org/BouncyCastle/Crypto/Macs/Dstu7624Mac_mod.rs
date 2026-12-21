use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+Dstu7624Mac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "Dstu7624Mac", feature = "Org+BouncyCastle+Crypto+Macs+Dstu7624Mac")]
    class Dstu7624Mac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub macSize: i32,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::Dstu7624Engine>,
            pub blockSize: i32,
            pub c: __il::Gc<__il::Il2CppArray<u8>>,
            pub cTemp: __il::Gc<__il::Il2CppArray<u8>>,
            pub kDelta: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(blockSizeBits: i32, q: i32);
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn Xor(c: __il::Gc<__il::Il2CppArray<u8>>, cOff: i32, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, xorResult: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(blockSizeBits: i32, q: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn processBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32);
        }
    }
}
