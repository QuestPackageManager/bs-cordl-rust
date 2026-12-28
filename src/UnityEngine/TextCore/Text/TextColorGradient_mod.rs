use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextColorGradient")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextColorGradient", feature = "UnityEngine+TextCore+Text+TextColorGradient")]
    class TextColorGradient: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub colorMode: crate::UnityEngine::TextCore::Text::ColorGradientMode,
            pub topLeft: crate::UnityEngine::Color,
            pub topRight: crate::UnityEngine::Color,
            pub bottomLeft: crate::UnityEngine::Color,
            pub bottomRight: crate::UnityEngine::Color,
            pub m_NativeInstance: crate::System::IntPtr,
        }
        consts {
            k_DefaultColorMode: crate::UnityEngine::TextCore::Text::ColorGradientMode = <crate::UnityEngine::TextCore::Text::ColorGradientMode>::FourCornersGradient;
        }
        methods {
            static fn CreateNative(tl: crate::UnityEngine::Color32, tr: crate::UnityEngine::Color32, bl: crate::UnityEngine::Color32, br: crate::UnityEngine::Color32, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn CreateNative_Injected(tl: __il::ByRef<crate::UnityEngine::Color32>, tr: __il::ByRef<crate::UnityEngine::Color32>, bl: __il::ByRef<crate::UnityEngine::Color32>, br: __il::ByRef<crate::UnityEngine::Color32>, managedObject: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn DestroyNative(nativeInstance: crate::System::IntPtr, managedObject: crate::System::IntPtr);
            inst fn MarkNativeDirty();
            ctor fn New_0();
            ctor fn New_Color1(color: crate::UnityEngine::Color);
            ctor fn New_Color_Color_Color_Color2(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color, color2: crate::UnityEngine::Color, color3: crate::UnityEngine::Color);
            inst fn OnDisable();
            inst fn OnValidate();
            static fn UpdateNative(instance: crate::System::IntPtr, tl: crate::UnityEngine::Color32, tr: crate::UnityEngine::Color32, bl: crate::UnityEngine::Color32, br: crate::UnityEngine::Color32);
            static fn UpdateNative_Injected(instance: crate::System::IntPtr, tl: __il::ByRef<crate::UnityEngine::Color32>, tr: __il::ByRef<crate::UnityEngine::Color32>, bl: __il::ByRef<crate::UnityEngine::Color32>, br: __il::ByRef<crate::UnityEngine::Color32>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Color1(color: crate::UnityEngine::Color) = ".ctor";
            inst fn _ctor_Color_Color_Color_Color2(color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color, color2: crate::UnityEngine::Color, color3: crate::UnityEngine::Color) = ".ctor";
            inst fn get_nativeInstance() -> crate::System::IntPtr;
        }
    }
}
