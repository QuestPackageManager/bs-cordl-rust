use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+Bootstring")]
cordl_type! {
    #[il2cpp("System.Globalization", "Bootstring", feature = "System+Globalization+Bootstring")]
    class Bootstring: __il::Il2CppObject {
        fields {
            pub delimiter: __il::Il2CppChar,
            pub base_num: i32,
            pub tmin: i32,
            pub tmax: i32,
            pub skew: i32,
            pub damp: i32,
            pub initial_bias: i32,
            pub initial_n: i32,
        }
        methods {
            inst fn Adapt(delta: i32, numPoints: i32, firstTime: bool) -> i32;
            inst fn Decode(s: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn DecodeDigit(c: __il::Il2CppChar) -> i32;
            inst fn Encode(s: __il::Gc<__il::Il2CppString>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn EncodeDigit(d: i32) -> __il::Il2CppChar;
            ctor fn New(delimiter: __il::Il2CppChar, baseNum: i32, tmin: i32, tmax: i32, skew: i32, damp: i32, initialBias: i32, initialN: i32);
            inst fn _ctor(delimiter: __il::Il2CppChar, baseNum: i32, tmin: i32, tmax: i32, skew: i32, damp: i32, initialBias: i32, initialN: i32) = ".ctor";
        }
    }
}
