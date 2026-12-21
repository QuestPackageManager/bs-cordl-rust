use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PipelineHelpURLAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PipelineHelpURLAttribute", feature = "UnityEngine+Rendering+PipelineHelpURLAttribute")]
    class PipelineHelpURLAttribute: crate::UnityEngine::HelpURLAttribute {
        fields {
            pub _pipelineName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _pageName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _pageHash_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(pipelineName: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(pipelineName: __il::Gc<__il::Il2CppString>, pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(7) fn get_URL() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pageHash() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pageName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pipelineName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
