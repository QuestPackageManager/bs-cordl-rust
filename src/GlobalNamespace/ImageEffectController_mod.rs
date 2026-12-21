use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ImageEffectController")]
cordl_type! {
    #[il2cpp("", "ImageEffectController", feature = "ImageEffectController")]
    class ImageEffectController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _renderImageCallback: __il::Gc<crate::GlobalNamespace::ImageEffectController_RenderImageCallback>,
        }
        types {
            #[cfg(feature = "ImageEffectController+RenderImageCallback")]
            pub RenderImageCallback = crate::GlobalNamespace::ImageEffectController_RenderImageCallback;
        }
        methods {
            ctor fn New();
            inst fn OnRenderImage(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn SetCallback(renderImageCallback: __il::Gc<crate::GlobalNamespace::ImageEffectController_RenderImageCallback>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ImageEffectController+RenderImageCallback")]
cordl_type! {
    #[il2cpp("", "ImageEffectController/RenderImageCallback", feature = "ImageEffectController+RenderImageCallback")]
    class ImageEffectController_RenderImageCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
