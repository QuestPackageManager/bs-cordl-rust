use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+SortKeyBuffer")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "SortKeyBuffer", feature = "Mono+Globalization+Unicode+SortKeyBuffer")]
    class SortKeyBuffer: __il::Il2CppObject {
        fields {
            pub l1b: __il::Gc<__il::Il2CppArray<u8>>,
            pub l2b: __il::Gc<__il::Il2CppArray<u8>>,
            pub l3b: __il::Gc<__il::Il2CppArray<u8>>,
            pub l4sb: __il::Gc<__il::Il2CppArray<u8>>,
            pub l4tb: __il::Gc<__il::Il2CppArray<u8>>,
            pub l4kb: __il::Gc<__il::Il2CppArray<u8>>,
            pub l4wb: __il::Gc<__il::Il2CppArray<u8>>,
            pub l5b: __il::Gc<__il::Il2CppArray<u8>>,
            pub source: __il::Gc<__il::Il2CppString>,
            pub l1: i32,
            pub l2: i32,
            pub l3: i32,
            pub l4s: i32,
            pub l4t: i32,
            pub l4k: i32,
            pub l4w: i32,
            pub l5: i32,
            pub lcid: i32,
            pub options: crate::System::Globalization::CompareOptions,
            pub processLevel2: bool,
            pub frenchSort: bool,
            pub frenchSorted: bool,
        }
        methods {
            inst fn AppendBufferPrimitive(value: u8, buf: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, bidx: __il::ByRefMut<i32>);
            inst fn AppendCJKExtension(lv1msb: u8, lv1lsb: u8);
            inst fn AppendKana(category: u8, lv1: u8, lv2: u8, lv3: u8, isSmallKana: bool, markType: u8, isKatakana: bool, isHalfWidth: bool);
            inst fn AppendLevel5(category: u8, lv1: u8);
            inst fn AppendNormal(category: u8, lv1: u8, lv2: u8, lv3: u8);
            inst fn GetOptimizedLength(data: __il::Gc<__il::Il2CppArray<u8>>, len: i32, defaultValue: u8) -> i32;
            inst fn GetResult() -> __il::Gc<crate::System::Globalization::SortKey>;
            inst fn GetResultAndReset() -> __il::Gc<crate::System::Globalization::SortKey>;
            inst fn Initialize(options: crate::System::Globalization::CompareOptions, lcid: i32, s: __il::Gc<__il::Il2CppString>, frenchSort: bool);
            ctor fn New(lcid: i32);
            inst fn Reset();
            inst fn _ctor(lcid: i32) = ".ctor";
        }
    }
}
