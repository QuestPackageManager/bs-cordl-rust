use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextJobSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextJobSystem", feature = "UnityEngine+UIElements+UITKTextJobSystem")]
    class UITKTextJobSystem: __il::Il2CppObject {
        fields {
            pub textJobDatasHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub textJobDatas: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UITKTextJobSystem_ManagedJobData>>>,
            pub hasPendingTextWork: bool,
            pub m_PrepareTextJobifiedCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub m_GenerateTextJobifiedCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub m_AddDrawEntriesCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UITKTextJobSystem+GenerateTextJobData")]
            pub GenerateTextJobData = crate::UnityEngine::UIElements::UITKTextJobSystem_GenerateTextJobData;
            #[cfg(feature = "UnityEngine+UIElements+UITKTextJobSystem+ManagedJobData")]
            pub ManagedJobData = crate::UnityEngine::UIElements::UITKTextJobSystem_ManagedJobData;
            #[cfg(feature = "UnityEngine+UIElements+UITKTextJobSystem+PrepareTextJobData")]
            pub PrepareTextJobData = crate::UnityEngine::UIElements::UITKTextJobSystem_PrepareTextJobData;
        }
        methods {
            inst fn AddDrawEntries(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            static fn ConvertMeshInfoToUIRVertex(meshInfos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MeshInfo>>, alloc: crate::UnityEngine::UIElements::TempMeshAllocator, visualElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, materials: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>>, verticesArray: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>>, indicesArray: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<u16>>>>, renderModes: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode>>>);
            inst fn GenerateText(mgc: __il::Gc<__il::Il2CppObject>, textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn GenerateTextJobified(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            static fn OnGetManagedJob(managedJobData: __il::Gc<crate::UnityEngine::UIElements::UITKTextJobSystem_ManagedJobData>);
            inst fn PrepareTextJobified(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextJobSystem+GenerateTextJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextJobSystem/GenerateTextJobData", feature = "UnityEngine+UIElements+UITKTextJobSystem+GenerateTextJobData")]
    struct UITKTextJobSystem_GenerateTextJobData {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub managedJobDataHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub alloc: crate::UnityEngine::UIElements::TempMeshAllocator,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextJobSystem+ManagedJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextJobSystem/ManagedJobData", feature = "UnityEngine+UIElements+UITKTextJobSystem+ManagedJobData")]
    class UITKTextJobSystem_ManagedJobData: __il::Il2CppObject {
        fields {
            pub visualElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub node: crate::UnityEngine::UIElements::MeshGenerationNode,
            pub materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>,
            pub renderModes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode>>,
            pub vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>,
            pub indices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<u16>>>,
            pub prepareSuccess: bool,
        }
        methods {
            ctor fn New();
            inst fn Release();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UITKTextJobSystem+PrepareTextJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UITKTextJobSystem/PrepareTextJobData", feature = "UnityEngine+UIElements+UITKTextJobSystem+PrepareTextJobData")]
    struct UITKTextJobSystem_PrepareTextJobData {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub managedJobDataHandle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
