use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPHelpURLAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPHelpURLAttribute", feature = "UnityEngine+Rendering+Universal+URPHelpURLAttribute")]
    class URPHelpURLAttribute: crate::UnityEngine::Rendering::CoreRPHelpURLAttribute {
        methods {
            ctor fn New(pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(pageName: __il::Gc<__il::Il2CppString>, pageHash: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
