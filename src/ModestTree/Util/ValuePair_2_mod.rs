use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Util+ValuePair_2")]
cordl_type! {
    #[il2cpp("ModestTree.Util", "ValuePair`2", feature = "ModestTree+Util+ValuePair_2")]
    class ValuePair_2<T1, T2>: __il::Il2CppObject {
        fields {
            pub First: T1,
            pub Second: T2,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ValuePair_2_1(that: __il::Gc<crate::ModestTree::Util::ValuePair_2<T1, T2>>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_T1_T2_1(first: T1, second: T2);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_T1_T2_1(first: T1, second: T2) = ".ctor";
        }
    }
}
