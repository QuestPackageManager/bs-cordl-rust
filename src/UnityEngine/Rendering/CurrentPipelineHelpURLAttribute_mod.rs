use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CurrentPipelineHelpURLAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CurrentPipelineHelpURLAttribute", feature = "UnityEngine+Rendering+CurrentPipelineHelpURLAttribute")]
    class CurrentPipelineHelpURLAttribute: crate::UnityEngine::HelpURLAttribute {
        fields {
            pub _pageName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _pageHash_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_URL() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pageHash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pageName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
