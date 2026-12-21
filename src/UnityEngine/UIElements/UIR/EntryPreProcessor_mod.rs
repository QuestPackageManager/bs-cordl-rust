use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryPreProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryPreProcessor", feature = "UnityEngine+UIElements+UIR+EntryPreProcessor")]
    class EntryPreProcessor: __il::Il2CppObject {
        fields {
            pub m_ChildrenIndex: i32,
            pub m_Allocs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>,
            pub m_HeadAllocs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>,
            pub m_TailAllocs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>,
            pub m_FlattenedEntries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Entry>>>,
            pub m_Pending: crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize,
            pub m_Mask: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>,
            pub m_IsPushingMask: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+EntryPreProcessor+AllocSize")]
            pub AllocSize = crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize;
        }
        methods {
            inst fn Add(vertexCount: i32, indexCount: i32);
            inst fn ClearReferences();
            inst fn DoEvaluate(entry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn Flush();
            ctor fn New();
            inst fn PreProcess(root: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn _ctor() = ".ctor";
            inst fn get_childrenIndex() -> i32;
            inst fn get_flattenedEntries() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::Entry>>>;
            inst fn get_headAllocs() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>;
            inst fn get_tailAllocs() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryPreProcessor+AllocSize")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryPreProcessor/AllocSize", feature = "UnityEngine+UIElements+UIR+EntryPreProcessor+AllocSize")]
    struct EntryPreProcessor_AllocSize {
        fields {
            pub vertexCount: i32,
            pub indexCount: i32,
        }
    }
}
