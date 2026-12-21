use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshGenerationNodeManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshGenerationNodeManager", feature = "UnityEngine+UIElements+MeshGenerationNodeManager")]
    class MeshGenerationNodeManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Nodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeImpl>>>,
            pub m_UsedCounter: i32,
            pub m_EntryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn CreateImpl(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, safe: bool) -> __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeImpl>;
            inst fn CreateNode(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, node: __il::ByRefMut<crate::UnityEngine::UIElements::MeshGenerationNode>);
            inst fn CreateUnsafeNode(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, node: __il::ByRefMut<crate::UnityEngine::UIElements::UnsafeMeshGenerationNode>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(entryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>);
            inst fn ResetAll();
            inst fn _ctor(entryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
