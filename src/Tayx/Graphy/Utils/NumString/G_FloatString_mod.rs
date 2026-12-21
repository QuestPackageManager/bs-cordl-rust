use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Utils+NumString+G_FloatString")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Utils.NumString", "G_FloatString", feature = "Tayx+Graphy+Utils+NumString+G_FloatString")]
    class G_FloatString: __il::Il2CppObject {
        consts {
            m_floatFormat: &'static str = "0.0";
        }
        methods {
            static fn Dispose();
            static fn FromIndex(i: i32) -> f32;
            static fn Init(minNegativeValue: f32, maxPositiveValue: f32);
            static fn ToFloat(i: i32) -> f32;
            static fn ToIndex(f: f32) -> i32;
            static fn ToInt(f: f32) -> i32;
            static fn ToStringNonAlloc_Il2CppString1(value: f32, format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToStringNonAlloc";
            static fn ToStringNonAlloc_f32_0(value: f32) -> __il::Gc<__il::Il2CppString> = "ToStringNonAlloc";
            static fn get_MaxValue() -> f32;
            static fn get_MinValue() -> f32;
        }
    }
}
