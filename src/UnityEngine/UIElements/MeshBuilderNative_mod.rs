use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshBuilderNative", feature = "UnityEngine+UIElements+MeshBuilderNative")]
    class MeshBuilderNative: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
            pub NativeBorderParams = crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams;
            #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
            pub NativeColorPage = crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage;
            #[cfg(feature = "UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
            pub NativeRectParams = crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams;
        }
        methods {
            static fn MakeBorder(borderParams: crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams, posZ: f32) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn MakeBorder_Injected(borderParams: __il::ByRef<crate::UnityEngine::UIElements::MeshBuilderNative_NativeBorderParams>, posZ: f32, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
            static fn MakeSolidRect(rectParams: crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams, posZ: f32) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn MakeSolidRect_Injected(rectParams: __il::ByRef<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>, posZ: f32, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
            static fn MakeTexturedRect(rectParams: crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams, posZ: f32) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn MakeTexturedRect_Injected(rectParams: __il::ByRef<crate::UnityEngine::UIElements::MeshBuilderNative_NativeRectParams>, posZ: f32, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
            static fn MakeVectorGraphics9SliceBackground(svgVertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::Vertex>>, svgIndices: __il::Gc<__il::Il2CppArray<u16>>, svgWidth: f32, svgHeight: f32, targetRect: crate::UnityEngine::Rect, sliceLTRB: crate::UnityEngine::Vector4, tint: crate::UnityEngine::Color, colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn MakeVectorGraphics9SliceBackground_Injected(svgVertices: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, svgIndices: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, svgWidth: f32, svgHeight: f32, targetRect: __il::ByRef<crate::UnityEngine::Rect>, sliceLTRB: __il::ByRef<crate::UnityEngine::Vector4>, tint: __il::ByRef<crate::UnityEngine::Color>, colorPage: __il::ByRef<crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage>, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
            static fn MakeVectorGraphicsStretchBackground(svgVertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::Vertex>>, svgIndices: __il::Gc<__il::Il2CppArray<u16>>, svgWidth: f32, svgHeight: f32, targetRect: crate::UnityEngine::Rect, sourceUV: crate::UnityEngine::Rect, scaleMode: crate::UnityEngine::ScaleMode, tint: crate::UnityEngine::Color, colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage) -> crate::UnityEngine::UIElements::MeshWriteDataInterface;
            static fn MakeVectorGraphicsStretchBackground_Injected(svgVertices: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, svgIndices: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, svgWidth: f32, svgHeight: f32, targetRect: __il::ByRef<crate::UnityEngine::Rect>, sourceUV: __il::ByRef<crate::UnityEngine::Rect>, scaleMode: crate::UnityEngine::ScaleMode, tint: __il::ByRef<crate::UnityEngine::Color>, colorPage: __il::ByRef<crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage>, ret: __il::ByRefMut<crate::UnityEngine::UIElements::MeshWriteDataInterface>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshBuilderNative/NativeBorderParams", feature = "UnityEngine+UIElements+MeshBuilderNative+NativeBorderParams")]
    struct MeshBuilderNative_NativeBorderParams {
        fields {
            pub rect: crate::UnityEngine::Rect,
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
            pub leftColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
            pub topColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
            pub rightColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
            pub bottomColorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshBuilderNative/NativeColorPage", feature = "UnityEngine+UIElements+MeshBuilderNative+NativeColorPage")]
    struct MeshBuilderNative_NativeColorPage {
        fields {
            pub isValid: i32,
            pub pageAndID: crate::UnityEngine::Color32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshBuilderNative/NativeRectParams", feature = "UnityEngine+UIElements+MeshBuilderNative+NativeRectParams")]
    struct MeshBuilderNative_NativeRectParams {
        fields {
            pub rect: crate::UnityEngine::Rect,
            pub subRect: crate::UnityEngine::Rect,
            pub uv: crate::UnityEngine::Rect,
            pub color: crate::UnityEngine::Color,
            pub scaleMode: crate::UnityEngine::ScaleMode,
            pub backgroundRepeatInstanceList: crate::System::IntPtr,
            pub backgroundRepeatInstanceListStartIndex: i32,
            pub backgroundRepeatInstanceListEndIndex: i32,
            pub topLeftRadius: crate::UnityEngine::Vector2,
            pub topRightRadius: crate::UnityEngine::Vector2,
            pub bottomRightRadius: crate::UnityEngine::Vector2,
            pub bottomLeftRadius: crate::UnityEngine::Vector2,
            pub backgroundRepeatRect: crate::UnityEngine::Rect,
            pub texture: crate::System::IntPtr,
            pub sprite: crate::System::IntPtr,
            pub vectorImage: crate::System::IntPtr,
            pub spriteTexture: crate::System::IntPtr,
            pub spriteVertices: crate::System::IntPtr,
            pub spriteUVs: crate::System::IntPtr,
            pub spriteTriangles: crate::System::IntPtr,
            pub spriteGeomRect: crate::UnityEngine::Rect,
            pub contentSize: crate::UnityEngine::Vector2,
            pub textureSize: crate::UnityEngine::Vector2,
            pub texturePixelsPerPoint: f32,
            pub leftSlice: i32,
            pub topSlice: i32,
            pub rightSlice: i32,
            pub bottomSlice: i32,
            pub sliceScale: f32,
            pub rectInset: crate::UnityEngine::Vector4,
            pub colorPage: crate::UnityEngine::UIElements::MeshBuilderNative_NativeColorPage,
            pub meshFlags: i32,
        }
    }
}
