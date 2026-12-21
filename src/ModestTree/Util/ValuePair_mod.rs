use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair")]
cordl_type! {
    #[il2cpp("ModestTree.Util", "ValuePair", feature = "ModestTree+Util+ValuePair")]
    class ValuePair: __il::Il2CppObject {
        methods {
            static fn _New_T1_T2_0<T1, T2>(first: T1, second: T2) -> __il::Gc<crate::ModestTree::Util::ValuePair_2<T1, T2>> = "New";
            static fn _New_T3_1<T1, T2, T3>(first: T1, second: T2, third: T3) -> __il::Gc<crate::ModestTree::Util::ValuePair_3<T1, T2, T3>> = "New";
            static fn _New_T3_T4_2<T1, T2, T3, T4>(first: T1, second: T2, third: T3, fourth: T4) -> __il::Gc<crate::ModestTree::Util::ValuePair_4<T1, T2, T3, T4>> = "New";
        }
    }
}
