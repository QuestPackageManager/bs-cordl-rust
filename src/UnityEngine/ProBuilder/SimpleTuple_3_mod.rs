use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SimpleTuple_3")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SimpleTuple`3", feature = "UnityEngine+ProBuilder+SimpleTuple_3")]
    struct SimpleTuple_3<T1, T2, T3> {
        fields {
            pub m_Item1: T1,
            pub m_Item2: T2,
            pub m_Item3: T3,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(item1: T1, item2: T2, item3: T3) = ".ctor";
            inst fn get_item1() -> T1;
            inst fn get_item2() -> T2;
            inst fn get_item3() -> T3;
            inst fn set_item1(value: T1);
            inst fn set_item2(value: T2);
            inst fn set_item3(value: T3);
        }
    }
}
