use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair_3")]
cordl_type! {
    #[il2cpp("ModestTree.Util", "ValuePair`3", feature = "ModestTree+Util+ValuePair_3")]
    class ValuePair_3<T1, T2, T3>: __il::Il2CppObject {
        fields {
            pub First: T1,
            pub Second: T2,
            pub Third: T3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValuePair_3_1(that: __il::Gc<crate::ModestTree::Util::ValuePair_3<T1, T2, T3>>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_T1_T2_T3_1(first: T1, second: T2, third: T3);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T1_T2_T3_1(first: T1, second: T2, third: T3) = ".ctor";
        }
    }
}
