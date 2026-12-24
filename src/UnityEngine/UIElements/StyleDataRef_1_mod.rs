use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleDataRef_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleDataRef`1", feature = "UnityEngine+UIElements+StyleDataRef_1")]
    struct StyleDataRef_1<T> {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleDataRef_1<T>>,
        }
        fields {
            pub m_Ref: __il::Gc<crate::UnityEngine::UIElements::StyleDataRef_1_RefCounted<T>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleDataRef_1+RefCounted")]
            pub RefCounted = crate::UnityEngine::UIElements::StyleDataRef_1_RefCounted<T>;
        }
        methods {
            inst fn Acquire() -> crate::UnityEngine::UIElements::StyleDataRef_1<T>;
            inst fn CopyFrom(other: crate::UnityEngine::UIElements::StyleDataRef_1<T>);
            static fn Create() -> crate::UnityEngine::UIElements::StyleDataRef_1<T>;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleDataRef_1_0(other: crate::UnityEngine::UIElements::StyleDataRef_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Read() -> T as __il::ByRefMut<T>;
            inst fn ReferenceEquals(other: crate::UnityEngine::UIElements::StyleDataRef_1<T>) -> bool;
            inst fn Release();
            inst fn Write() -> T as __il::ByRefMut<T>;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::StyleDataRef_1<T>, rhs: crate::UnityEngine::UIElements::StyleDataRef_1<T>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleDataRef_1+RefCounted")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleDataRef`1/RefCounted", feature = "UnityEngine+UIElements+StyleDataRef_1+RefCounted")]
    class StyleDataRef_1_RefCounted<T>: __il::Il2CppObject {
        fields {
            pub m_RefCount: i32,
            pub m_Id: u32,
            pub value: T,
        }
        methods {
            inst fn Acquire();
            inst fn Copy() -> __il::Gc<crate::UnityEngine::UIElements::StyleDataRef_1_RefCounted<T>>;
            ctor fn New();
            inst fn Release();
            inst fn _ctor() = ".ctor";
            inst fn get_refCount() -> i32;
        }
    }
}
