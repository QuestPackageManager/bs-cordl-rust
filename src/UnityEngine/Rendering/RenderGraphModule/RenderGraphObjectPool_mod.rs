use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphObjectPool", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool")]
    class RenderGraphObjectPool: __il::Il2CppObject {
        fields {
            pub m_ArrayPool: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, i32>, __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub m_AllocatedArrays: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppObject>, crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, i32>>>>,
            pub m_AllocatedMaterialPropertyBlocks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MaterialPropertyBlock>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPoolBase")]
            pub SharedObjectPoolBase = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool_SharedObjectPoolBase;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPool_1")]
            pub SharedObjectPool_1<T> = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool_SharedObjectPool_1<T>;
        }
        methods {
            inst fn Cleanup();
            inst fn Get<T>() -> T;
            inst fn GetTempArray<T>(_cordl_size: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn GetTempMaterialPropertyBlock() -> __il::Gc<crate::UnityEngine::MaterialPropertyBlock>;
            inst fn IsEmpty() -> bool;
            ctor fn New();
            inst fn Release<T>(value: T);
            inst fn ReleaseAllTempAlloc();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPoolBase"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphObjectPool/SharedObjectPoolBase", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPoolBase")]
    class RenderGraphObjectPool_SharedObjectPoolBase: __il::Il2CppObject {
        methods {
            virtual(4) fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPool_1"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphObjectPool/SharedObjectPool`1", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphObjectPool+SharedObjectPool_1")]
    class RenderGraphObjectPool_SharedObjectPool_1<T>: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool_SharedObjectPoolBase {
        methods {
            static fn AllocatePool() -> __il::Gc<crate::UnityEngine::Pool::ObjectPool_1<T>>;
            virtual(4) fn Clear();
            static fn Get() -> T;
            ctor fn New();
            static fn Release(toRelease: T);
            inst fn _ctor() = ".ctor";
        }
    }
}
