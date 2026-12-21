use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+PhysXGeometryHolderExtension")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "PhysXGeometryHolderExtension", feature = "UnityEngine+LowLevelPhysics+PhysXGeometryHolderExtension")]
    class PhysXGeometryHolderExtension: __il::Il2CppObject {
        methods {
            static fn GetGeometryHolder(col: __il::Gc<crate::UnityEngine::Collider>) -> crate::UnityEngine::LowLevelPhysics::GeometryHolder;
            static fn GetGeometryHolder_Injected(col: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics::GeometryHolder>);
        }
    }
}
