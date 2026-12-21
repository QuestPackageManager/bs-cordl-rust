use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ContextContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ContextContainer", feature = "UnityEngine+Rendering+ContextContainer")]
    class ContextContainer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Items: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ContextContainer_Item>>,
            pub m_ActiveItemIndices: __il::Gc<crate::System::Collections::Generic::List_1<u32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ContextContainer+Item")]
            pub Item = crate::UnityEngine::Rendering::ContextContainer_Item;
            #[cfg(feature = "UnityEngine+Rendering+ContextContainer+TypeId_1")]
            pub TypeId_1<T> = crate::UnityEngine::Rendering::ContextContainer_TypeId_1<T>;
        }
        methods {
            inst fn Contains_0<T>() -> bool = "Contains";
            inst fn Contains_u32_1(typeId: u32) -> bool = "Contains";
            inst fn Create<T>() -> T;
            inst fn CreateAndGetData<T>(typeId: u32) -> T;
            inst fn Dispose();
            inst fn Get<T>() -> T;
            inst fn GetOrCreate<T>() -> T;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ContextContainer+Item")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ContextContainer/Item", feature = "UnityEngine+Rendering+ContextContainer+Item")]
    struct ContextContainer_Item {
        fields {
            pub storage: __il::Gc<crate::UnityEngine::Rendering::ContextItem>,
            pub isSet: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ContextContainer+TypeId_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ContextContainer/TypeId`1", feature = "UnityEngine+Rendering+ContextContainer+TypeId_1")]
    class ContextContainer_TypeId_1<T>: __il::Il2CppObject {}
}
