use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Utils+NumString+G_IntString")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Utils.NumString", "G_IntString", feature = "Tayx+Graphy+Utils+NumString+G_IntString")]
    class G_IntString: __il::Il2CppObject {
        methods {
            static fn Dispose();
            static fn Init(minNegativeValue: i32, maxPositiveValue: i32);
            static fn ToStringNonAlloc(value: i32) -> __il::Gc<__il::Il2CppString>;
            static fn get_MaxValue() -> i32;
            static fn get_MinValue() -> i32;
        }
    }
}
