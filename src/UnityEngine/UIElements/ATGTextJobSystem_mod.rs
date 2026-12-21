use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextJobSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextJobSystem", feature = "UnityEngine+UIElements+ATGTextJobSystem")]
    class ATGTextJobSystem: __il::Il2CppObject {
        fields {
            pub textJobDatasHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub textJobDatas: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::ATGTextJobSystem_ManagedJobData>>>,
            pub hasPendingTextWork: bool,
            pub m_GenerateTextJobifiedCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub m_PopulateGlyphsCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub m_AddDrawEntriesCallback: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationCallback>,
            pub m_PrepareShapingDataList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::TextElement>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ATGTextJobSystem+ConvertToUIRVertexJobData")]
            pub ConvertToUIRVertexJobData = crate::UnityEngine::UIElements::ATGTextJobSystem_ConvertToUIRVertexJobData;
            #[cfg(feature = "UnityEngine+UIElements+ATGTextJobSystem+GenerateTextJobData")]
            pub GenerateTextJobData = crate::UnityEngine::UIElements::ATGTextJobSystem_GenerateTextJobData;
            #[cfg(feature = "UnityEngine+UIElements+ATGTextJobSystem+ManagedJobData")]
            pub ManagedJobData = crate::UnityEngine::UIElements::ATGTextJobSystem_ManagedJobData;
            #[cfg(feature = "UnityEngine+UIElements+ATGTextJobSystem+PrepareShapingJob")]
            pub PrepareShapingJob = crate::UnityEngine::UIElements::ATGTextJobSystem_PrepareShapingJob;
        }
        methods {
            inst fn AddDrawEntries(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            static fn ConvertMeshInfoToUIRVertex(meshInfos: crate::System::Span_1<crate::UnityEngine::TextCore::Text::ATGMeshInfo>, alloc: crate::UnityEngine::UIElements::TempMeshAllocator, visualElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>, textElementIndicesByMesh: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>>, hasMultipleColorsByMesh: __il::Gc<crate::System::Collections::Generic::List_1<bool>>, atlases: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Texture2D>>>>, verticesArray: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>>, indicesArray: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<u16>>>>, renderModes: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode>>>, sdfScales: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<f32>>>);
            inst fn GenerateText(mgc: __il::Gc<__il::Il2CppObject>, textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
            inst fn GenerateTextJobified(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn PopulateGlyphs(mgc: __il::Gc<__il::Il2CppObject>, _cordl__: __il::Gc<__il::Il2CppObject>);
            inst fn PrepareShapingBeforeLayout(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn PrepareTextElementForJobsOnMainThread(textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextJobSystem+ConvertToUIRVertexJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextJobSystem/ConvertToUIRVertexJobData", feature = "UnityEngine+UIElements+ATGTextJobSystem+ConvertToUIRVertexJobData")]
    struct ATGTextJobSystem_ConvertToUIRVertexJobData {
        implements {
            crate::Unity::Jobs::IJobFor,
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextJobSystem+GenerateTextJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextJobSystem/GenerateTextJobData", feature = "UnityEngine+UIElements+ATGTextJobSystem+GenerateTextJobData")]
    struct ATGTextJobSystem_GenerateTextJobData {
        implements {
            crate::Unity::Jobs::IJobFor,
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextJobSystem+ManagedJobData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextJobSystem/ManagedJobData", feature = "UnityEngine+UIElements+ATGTextJobSystem+ManagedJobData")]
    class ATGTextJobSystem_ManagedJobData: __il::Il2CppObject {
        fields {
            pub textElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub node: crate::UnityEngine::UIElements::MeshGenerationNode,
            pub textInfo: crate::__cordl::Padding<24, u64>,
            pub success: bool,
            pub atlases: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub sdfScales: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>,
            pub indices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<u16>>>,
            pub renderModes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode>>,
            pub textElementIndicesByMesh: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>>,
            pub hasMultipleColorsByMesh: __il::Gc<crate::System::Collections::Generic::List_1<bool>>,
            pub missingGlyphsPerFontAsset: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>>>,
            pub hasMissingGlyphs: bool,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ATGTextJobSystem+PrepareShapingJob")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ATGTextJobSystem/PrepareShapingJob", feature = "UnityEngine+UIElements+ATGTextJobSystem+PrepareShapingJob")]
    struct ATGTextJobSystem_PrepareShapingJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub managedJobDataHandle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
