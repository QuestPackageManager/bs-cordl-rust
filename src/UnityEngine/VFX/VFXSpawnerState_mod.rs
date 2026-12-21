use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpawnerState")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpawnerState", feature = "UnityEngine+VFX+VFXSpawnerState")]
    class VFXSpawnerState: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Owner: bool,
            pub m_WrapEventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
        }
        methods {
            static fn CreateSpawnerStateWrapper() -> __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>;
            inst fn Dispose();
            virtual(1) fn Finalize();
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            ctor fn New(ptr: crate::System::IntPtr, owner: bool);
            inst fn PrepareWrapper();
            inst fn Release();
            inst fn SetWrapValue(ptrToSpawnerState: crate::System::IntPtr, ptrToEventAttribute: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr, owner: bool) = ".ctor";
        }
    }
}
