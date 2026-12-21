use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StructMultiKey_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StructMultiKey`2", feature = "Newtonsoft+Json+Utilities+StructMultiKey_2")]
    struct StructMultiKey_2<T1, T2> {
        implements {
            crate::System::IEquatable_1<crate::Newtonsoft::Json::Utilities::StructMultiKey_2<T1, T2>>,
        }
        fields {
            pub Value1: T1,
            pub Value2: T2,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StructMultiKey_2_1(other: crate::Newtonsoft::Json::Utilities::StructMultiKey_2<T1, T2>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(v1: T1, v2: T2) = ".ctor";
        }
    }
}
