use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+BackgroundRepeatInstance")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/BackgroundRepeatInstance", feature = "UnityEngine+UIElements+UIR+MeshGenerator+BackgroundRepeatInstance")]
    struct MeshGenerator_BackgroundRepeatInstance {
        fields {
            pub rect: crate::UnityEngine::Rect,
            pub backgroundRepeatRect: crate::UnityEngine::Rect,
            pub uv: crate::UnityEngine::Rect,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+BorderParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/BorderParams", feature = "UnityEngine+UIElements+UIR+MeshGenerator+BorderParams")]
    struct MeshGenerator_BorderParams {
        fields {
            pub rect: crate::UnityEngine::Rect,
            pub playmodeTintColor: crate::UnityEngine::Color,
            pub leftColor: crate::UnityEngine::Color,
            pub topColor: crate::UnityEngine::Color,
            pub rightColor: crate::UnityEngine::Color,
            pub bottomColor: crate::UnityEngine::Color,
            pub leftWidth: f32,
            pub topWidth: f32,
            pub rightWidth: f32,
            pub bottomWidth: f32,
            pub topLeftRadius: crate::UnityEngine::Vector2,
            pub topRightRadius: crate::UnityEngine::Vector2,
            pub bottomRightRadius: crate::UnityEngine::Vector2,
            pub bottomLeftRadius: crate::UnityEngine::Vector2,
            pub leftColorPage: crate::UnityEngine::UIElements::ColorPage,
            pub topColorPage: crate::UnityEngine::UIElements::ColorPage,
            pub rightColorPage: crate::UnityEngine::UIElements::ColorPage,
            pub bottomColorPage: crate::UnityEngine::UIElements::ColorPage,
        }
        methods {
            inst fn ToNativeParams(nativeBorderParams: __il::ByRefMut<crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+RectangleParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/RectangleParams", feature = "UnityEngine+UIElements+UIR+MeshGenerator+RectangleParams")]
    struct MeshGenerator_RectangleParams {
        fields {
            pub rect: crate::UnityEngine::Rect,
            pub uv: crate::UnityEngine::Rect,
            pub color: crate::UnityEngine::Color,
            pub subRect: crate::UnityEngine::Rect,
            pub backgroundRepeatRect: crate::UnityEngine::Rect,
            pub backgroundRepeatInstanceList: __il::Gc<crate::UnityEngine::UIElements::UIR::NativePagedList_1<crate::UnityEngine::UIElements::UIR::MeshGenerator_BackgroundRepeatInstance>>,
            pub backgroundRepeatInstanceListStartIndex: i32,
            pub backgroundRepeatInstanceListEndIndex: i32,
            pub backgroundPositionX: crate::UnityEngine::UIElements::BackgroundPosition,
            pub backgroundPositionY: crate::UnityEngine::UIElements::BackgroundPosition,
            pub backgroundRepeat: crate::UnityEngine::UIElements::BackgroundRepeat,
            pub backgroundSize: crate::UnityEngine::UIElements::BackgroundSize,
            pub texture: __il::Gc<crate::UnityEngine::Texture>,
            pub sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub vectorImage: __il::Gc<crate::UnityEngine::UIElements::VectorImage>,
            pub scaleMode: crate::UnityEngine::ScaleMode,
            pub playmodeTintColor: crate::UnityEngine::Color,
            pub topLeftRadius: crate::UnityEngine::Vector2,
            pub topRightRadius: crate::UnityEngine::Vector2,
            pub bottomRightRadius: crate::UnityEngine::Vector2,
            pub bottomLeftRadius: crate::UnityEngine::Vector2,
            pub contentSize: crate::UnityEngine::Vector2,
            pub textureSize: crate::UnityEngine::Vector2,
            pub leftSlice: i32,
            pub topSlice: i32,
            pub rightSlice: i32,
            pub bottomSlice: i32,
            pub sliceScale: f32,
            pub spriteGeomRect: crate::UnityEngine::Rect,
            pub rectInset: crate::UnityEngine::Vector4,
            pub colorPage: crate::UnityEngine::UIElements::ColorPage,
            pub meshFlags: crate::UnityEngine::UIElements::MeshGenerationContext_MeshFlags,
        }
        methods {
            static fn AdjustSpriteUVsForScaleMode(containerRect: crate::UnityEngine::Rect, srcRect: crate::UnityEngine::Rect, spriteGeomRect: crate::UnityEngine::Rect, sprite: __il::Gc<crate::UnityEngine::Sprite>, scaleMode: crate::UnityEngine::ScaleMode, rectOut: __il::ByRefMut<crate::UnityEngine::Rect>, uvOut: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn AdjustUVsForScaleMode(rect: crate::UnityEngine::Rect, uv: crate::UnityEngine::Rect, texture: __il::Gc<crate::UnityEngine::Texture>, scaleMode: crate::UnityEngine::ScaleMode, rectOut: __il::ByRefMut<crate::UnityEngine::Rect>, uvOut: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn ApplyPackingRotation(uv: crate::UnityEngine::Rect, rotation: crate::UnityEngine::SpritePackingRotation) -> crate::UnityEngine::Rect;
            static fn ComputeGeomRect(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Rect;
            static fn ComputeUVRect(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Rect;
            inst fn HasRadius(epsilon: f32) -> bool;
            inst fn HasSlices(epsilon: f32) -> bool;
            static fn MakeSprite(containerRect: crate::UnityEngine::Rect, subRect: crate::UnityEngine::Rect, sprite: __il::Gc<crate::UnityEngine::Sprite>, scaleMode: crate::UnityEngine::ScaleMode, playModeTintColor: crate::UnityEngine::Color, hasRadius: bool, slices: __il::ByRefMut<crate::UnityEngine::Vector4>, useForRepeat: bool) -> crate::UnityEngine::UIElements::UIR::MeshGenerator_RectangleParams;
            static fn MakeTextured(rect: crate::UnityEngine::Rect, uv: crate::UnityEngine::Rect, texture: __il::Gc<crate::UnityEngine::Texture>, scaleMode: crate::UnityEngine::ScaleMode, playModeTintColor: crate::UnityEngine::Color) -> crate::UnityEngine::UIElements::UIR::MeshGenerator_RectangleParams;
            static fn MakeVectorTextured(rect: crate::UnityEngine::Rect, uv: crate::UnityEngine::Rect, vectorImage: __il::Gc<crate::UnityEngine::UIElements::VectorImage>, scaleMode: crate::UnityEngine::ScaleMode, playModeTintColor: crate::UnityEngine::Color) -> crate::UnityEngine::UIElements::UIR::MeshGenerator_RectangleParams;
            static fn RectIntersection(a: crate::UnityEngine::Rect, b: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect;
            inst fn ToNativeParams(nativeRectParams: __il::ByRefMut<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+RepeatRectUV")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/RepeatRectUV", feature = "UnityEngine+UIElements+UIR+MeshGenerator+RepeatRectUV")]
    struct MeshGenerator_RepeatRectUV {
        fields {
            pub rect: crate::UnityEngine::Rect,
            pub uv: crate::UnityEngine::Rect,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+TessellationJob")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/TessellationJob", feature = "UnityEngine+UIElements+UIR+MeshGenerator+TessellationJob")]
    struct MeshGenerator_TessellationJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub allocator: crate::UnityEngine::UIElements::TempMeshAllocator,
            pub jobParameters: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::UIR::MeshGenerator_TessellationJobParameters>,
        }
        methods {
            inst fn DrawBorder(node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode, borderParams: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::MeshGenerator_BorderParams>);
            inst fn DrawRectangle(node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode, rectParams: __il::ByRefMut<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>, tex: __il::Gc<crate::UnityEngine::Texture>);
            inst fn DrawSprite(node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode, rectParams: __il::ByRefMut<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>, sprite: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn DrawVectorImage(node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode, rectParams: __il::ByRefMut<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>, vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn Execute(i: i32);
            inst fn ExtractHandle<T>(handlePtr: crate::System::IntPtr) -> T;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerator+TessellationJobParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerator/TessellationJobParameters", feature = "UnityEngine+UIElements+UIR+MeshGenerator+TessellationJobParameters")]
    struct MeshGenerator_TessellationJobParameters {
        fields {
            pub isBorderJob: bool,
            pub rectParams: crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams,
            pub borderParams: crate::UnityEngine::UIElements::UIR::MeshGenerator_BorderParams,
            pub node: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode,
        }
    }
}
