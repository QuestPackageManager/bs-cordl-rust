use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+Gost28147Mac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "Gost28147Mac", feature = "Org+BouncyCastle+Crypto+Macs+Gost28147Mac")]
    class Gost28147Mac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub bufOff: i32,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub mac: __il::Gc<__il::Il2CppArray<u8>>,
            pub firstStep: bool,
            pub workingKey: __il::Gc<__il::Il2CppArray<i32>>,
            pub macIV: __il::Gc<__il::Il2CppArray<u8>>,
            pub S: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            blockSize: i32 = 8i32;
            macSize: i32 = 4i32;
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            static fn CM5func(buf: __il::Gc<__il::Il2CppArray<u8>>, bufOff: i32, mac: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            static fn GenerateWorkingKey(userKey: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn _ctor() = ".ctor";
            static fn bytesToint(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32) -> i32;
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn gost28147MacFunc(workingKey: __il::Gc<__il::Il2CppArray<i32>>, input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn gost28147_mainStep(n1: i32, key: i32) -> i32;
            static fn intTobytes(num: i32, output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
        }
    }
}
