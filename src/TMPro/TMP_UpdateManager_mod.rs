use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_UpdateManager")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_UpdateManager", feature = "TMPro+TMP_UpdateManager")]
    class TMP_UpdateManager: __il::Il2CppObject {
        fields {
            pub m_LayoutQueueLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_LayoutRebuildQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Text>>>,
            pub m_GraphicQueueLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_GraphicRebuildQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Text>>>,
            pub m_InternalUpdateLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_InternalUpdateQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Text>>>,
            pub m_CullingUpdateLookup: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_CullingUpdateQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_Text>>>,
        }
        methods {
            inst fn DoRebuilds();
            inst fn InternalRegisterTextElementForCullingUpdate(element: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalRegisterTextElementForGraphicRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalRegisterTextElementForLayoutRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalRegisterTextObjectForUpdate(textObject: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalUnRegisterTextElementForGraphicRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalUnRegisterTextElementForLayoutRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn InternalUnRegisterTextObjectForUpdate(textObject: __il::Gc<crate::TMPro::TMP_Text>);
            ctor fn New();
            inst fn OnCameraPreCull();
            static fn RegisterTextElementForCullingUpdate(element: __il::Gc<crate::TMPro::TMP_Text>);
            static fn RegisterTextElementForGraphicRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            static fn RegisterTextElementForLayoutRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            static fn RegisterTextObjectForUpdate(textObject: __il::Gc<crate::TMPro::TMP_Text>);
            static fn UnRegisterTextElementForRebuild(element: __il::Gc<crate::TMPro::TMP_Text>);
            static fn UnRegisterTextObjectForUpdate(textObject: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::TMPro::TMP_UpdateManager>;
        }
    }
}
