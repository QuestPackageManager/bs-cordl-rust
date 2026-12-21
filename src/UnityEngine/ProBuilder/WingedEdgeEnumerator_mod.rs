use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+WingedEdgeEnumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "WingedEdgeEnumerator", feature = "UnityEngine+ProBuilder+WingedEdgeEnumerator")]
    class WingedEdgeEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_Start: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>,
            pub m_Current: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(start: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(start: __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::UnityEngine::ProBuilder::WingedEdge>;
        }
    }
}
