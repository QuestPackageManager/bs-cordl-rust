use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderPathCompatibleAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderPathCompatibleAttribute", feature = "UnityEngine+Rendering+Universal+RenderPathCompatibleAttribute")]
    class RenderPathCompatibleAttribute: crate::System::Attribute {
        fields {
            pub renderPath: crate::UnityEngine::Rendering::Universal::RenderPathCompatibility,
        }
        methods {
            ctor fn New(renderPath: crate::UnityEngine::Rendering::Universal::RenderPathCompatibility);
            inst fn _ctor(renderPath: crate::UnityEngine::Rendering::Universal::RenderPathCompatibility) = ".ctor";
        }
    }
}
