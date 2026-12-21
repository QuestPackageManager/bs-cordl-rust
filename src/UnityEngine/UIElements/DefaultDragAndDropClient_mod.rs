use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DefaultDragAndDropClient")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DefaultDragAndDropClient", feature = "UnityEngine+UIElements+DefaultDragAndDropClient")]
    class DefaultDragAndDropClient: crate::UnityEngine::UIElements::DragAndDropData {
        implements {
            crate::UnityEngine::UIElements::IDragAndDrop,
        }
        fields {
            pub m_GenericData: __il::Gc<crate::System::Collections::Hashtable>,
            pub m_DraggedInfoLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
            pub m_VisualMode: crate::UnityEngine::UIElements::DragVisualMode,
            pub m_UnityObjectReferences: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Object>>>,
        }
        methods {
            inst fn AcceptDrag();
            inst fn DragCleanup();
            virtual(4) fn GetGenericData(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn SetVisualMode(mode: crate::UnityEngine::UIElements::DragVisualMode);
            inst fn StartDrag(args: crate::UnityEngine::UIElements::StartDragArgs, pointerPosition: crate::UnityEngine::Vector3);
            inst fn UpdateDrag(pointerPosition: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
            inst fn get_data() -> __il::Gc<crate::UnityEngine::UIElements::DragAndDropData>;
            virtual(5) fn get_source() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
