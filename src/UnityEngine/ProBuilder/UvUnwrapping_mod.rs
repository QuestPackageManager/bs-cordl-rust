use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+UvUnwrapping")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "UvUnwrapping", feature = "UnityEngine+ProBuilder+UvUnwrapping")]
    class UvUnwrapping: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+UvUnwrapping+UVTransform")]
            pub UVTransform = crate::UnityEngine::ProBuilder::UvUnwrapping_UVTransform;
        }
        methods {
            static fn ApplyUVAnchor(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, anchor: crate::UnityEngine::ProBuilder::AutoUnwrapSettings_Anchor);
            static fn ApplyUVSettings(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, uvSettings: crate::UnityEngine::ProBuilder::AutoUnwrapSettings);
            static fn CalculateDelta(src: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, srcIndices: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, dst: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, dstIndices: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::ProBuilder::UvUnwrapping_UVTransform;
            static fn CopyUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, source: __il::Gc<crate::UnityEngine::ProBuilder::Face>, dest: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            static fn GetAutoUnwrapSettings(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            static fn GetIndex(collection: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, index: i32) -> i32;
            static fn GetRotatedSize(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indices: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, center: crate::UnityEngine::Vector2, rotation: f32) -> crate::UnityEngine::Vector2;
            static fn GetUVTransform(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> crate::UnityEngine::ProBuilder::UvUnwrapping_UVTransform;
            static fn ProjectTextureGroup(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, group: i32, unwrapSettings: crate::UnityEngine::ProBuilder::AutoUnwrapSettings);
            static fn ScaleUVs(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, scale: crate::UnityEngine::Vector2, bounds: __il::Gc<crate::UnityEngine::ProBuilder::Bounds2D>);
            static fn SetAutoAndAlignUnwrapParamsToUVs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, facesToConvert: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            static fn SetAutoUV(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, _cordl_auto: bool);
            static fn Unwrap(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>, projection: crate::UnityEngine::Vector3);
            static fn UpgradeAutoUVScaleOffset(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+UvUnwrapping+UVTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "UvUnwrapping/UVTransform", feature = "UnityEngine+ProBuilder+UvUnwrapping+UVTransform")]
    struct UvUnwrapping_UVTransform {
        fields {
            pub translation: crate::UnityEngine::Vector2,
            pub rotation: f32,
            pub scale: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
