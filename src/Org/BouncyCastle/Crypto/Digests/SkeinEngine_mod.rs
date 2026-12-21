use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinEngine", feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine")]
    class SkeinEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::IMemoable,
        }
        fields {
            pub threefish: __il::Gc<crate::Org::BouncyCastle::Crypto::Engines::ThreefishEngine>,
            pub outputSizeBytes: i32,
            pub chain: __il::Gc<__il::Il2CppArray<u64>>,
            pub initialState: __il::Gc<__il::Il2CppArray<u64>>,
            pub key: __il::Gc<__il::Il2CppArray<u8>>,
            pub preMessageParameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter>>>,
            pub postMessageParameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter>>>,
            pub ubi: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UBI>,
            pub singleByte: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            PARAM_TYPE_CONFIG: i32 = 4i32;
            PARAM_TYPE_KEY: i32 = 0i32;
            PARAM_TYPE_MESSAGE: i32 = 48i32;
            PARAM_TYPE_OUTPUT: i32 = 63i32;
            SKEIN_1024: i32 = 1024i32;
            SKEIN_256: i32 = 256i32;
            SKEIN_512: i32 = 512i32;
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+Configuration")]
            pub Configuration = crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Configuration;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+Parameter")]
            pub Parameter = crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+UBI")]
            pub UBI = crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UBI;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+UbiTweak")]
            pub UbiTweak = crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UbiTweak;
        }
        methods {
            inst fn CheckInitialised();
            static fn Clone(data: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter>>>, existing: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_Parameter>>>;
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>;
            inst fn CopyIn(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>);
            inst fn CreateInitialState();
            inst fn DoFinal(outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::SkeinParameters>);
            inst fn InitParams(parameters: __il::Gc<crate::System::Collections::IDictionary>);
            static fn InitialState(blockSize: i32, outputSize: i32, state: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New_SkeinEngine1(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>);
            ctor fn New_i32_i32_0(blockSizeBits: i32, outputSizeBits: i32);
            inst fn Output(outputSequence: u64, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, outputBytes: i32);
            inst fn Reset_1() = "Reset";
            inst fn Reset_IMemoable0(other: __il::Gc<crate::Org::BouncyCastle::Utilities::IMemoable>) = "Reset";
            inst fn UbiComplete(_cordl_type: i32, value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn UbiFinal();
            inst fn UbiInit(_cordl_type: i32);
            inst fn Update_Il2CppArray_i32_i32_1(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32) = "Update";
            inst fn Update_u8_0(inByte: u8) = "Update";
            static fn VariantIdentifier(blockSizeBytes: i32, outputSizeBytes: i32) -> i32;
            inst fn _ctor_SkeinEngine1(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>) = ".ctor";
            inst fn _ctor_i32_i32_0(blockSizeBits: i32, outputSizeBits: i32) = ".ctor";
            inst fn get_BlockSize() -> i32;
            inst fn get_OutputSize() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinEngine+Configuration")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinEngine/Configuration", feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+Configuration")]
    class SkeinEngine_Configuration: __il::Il2CppObject {
        fields {
            pub bytes: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(outputSizeBits: i64);
            inst fn _ctor(outputSizeBits: i64) = ".ctor";
            inst fn get_Bytes() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinEngine+Parameter")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinEngine/Parameter", feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+Parameter")]
    class SkeinEngine_Parameter: __il::Il2CppObject {
        fields {
            pub _cordl_type: i32,
            pub value: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(_cordl_type: i32, value: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(_cordl_type: i32, value: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Type() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinEngine+UBI")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinEngine/UBI", feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+UBI")]
    class SkeinEngine_UBI: __il::Il2CppObject {
        fields {
            pub tweak: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UbiTweak>,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>,
            pub currentBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub currentOffset: i32,
            pub message: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u64>>);
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>, blockSize: i32);
            inst fn ProcessBlock(output: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn Reset_SkeinEngine_UBI0(ubi: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UBI>) = "Reset";
            inst fn Reset_i32_1(_cordl_type: i32) = "Reset";
            inst fn Update(value: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32, output: __il::Gc<__il::Il2CppArray<u64>>);
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine>, blockSize: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Digests+SkeinEngine+UbiTweak")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Digests", "SkeinEngine/UbiTweak", feature = "Org+BouncyCastle+Crypto+Digests+SkeinEngine+UbiTweak")]
    class SkeinEngine_UbiTweak: __il::Il2CppObject {
        fields {
            pub tweak: __il::Gc<__il::Il2CppArray<u64>>,
            pub extendedPosition: bool,
        }
        consts {
            LOW_RANGE: u64 = 18446744069414584320u64;
            T1_FINAL: u64 = 9223372036854775808u64;
            T1_FIRST: u64 = 4611686018427387904u64;
        }
        methods {
            inst fn AdvancePosition(advance: i32);
            inst fn GetWords() -> __il::Gc<__il::Il2CppArray<u64>>;
            ctor fn New();
            inst fn Reset_1() = "Reset";
            inst fn Reset_SkeinEngine_UbiTweak0(tweak: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::SkeinEngine_UbiTweak>) = "Reset";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Final() -> bool;
            inst fn get_First() -> bool;
            inst fn get_Type() -> u32;
            inst fn set_Final(value: bool);
            inst fn set_First(value: bool);
            inst fn set_Type(value: u32);
        }
    }
}
