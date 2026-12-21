use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+SharedDecalEntityManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "SharedDecalEntityManager", feature = "UnityEngine+Rendering+Universal+SharedDecalEntityManager")]
    class SharedDecalEntityManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_DecalEntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_ReferenceCounter: i32,
        }
        methods {
            inst fn Dispose();
            inst fn Get() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>;
            ctor fn New();
            inst fn OnAllDecalPropertyChange();
            inst fn OnDecalAdd(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            inst fn OnDecalMaterialChange(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            inst fn OnDecalPropertyChange(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            inst fn OnDecalRemove(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            inst fn Release(decalEntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor() = ".ctor";
        }
    }
}
