use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RaycastHit")]
cordl_type! {
    #[il2cpp("UnityEngine", "RaycastHit", feature = "UnityEngine+RaycastHit")]
    struct RaycastHit {
        fields {
            pub m_Point: crate::UnityEngine::Vector3,
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_FaceID: u32,
            pub m_Distance: f32,
            pub m_UV: crate::UnityEngine::Vector2,
            pub m_Collider: crate::UnityEngine::EntityId,
        }
        methods {
            static fn CalculateRaycastTexCoord(colliderInstanceID: crate::UnityEngine::EntityId, uv: crate::UnityEngine::Vector2, pos: crate::UnityEngine::Vector3, face: u32, textcoord: i32) -> crate::UnityEngine::Vector2;
            static fn CalculateRaycastTexCoord_Injected(colliderInstanceID: __il::ByRef<crate::UnityEngine::EntityId>, uv: __il::ByRef<crate::UnityEngine::Vector2>, pos: __il::ByRef<crate::UnityEngine::Vector3>, face: u32, textcoord: i32, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_articulationBody() -> __il::Gc<crate::UnityEngine::ArticulationBody>;
            inst fn get_barycentricCoordinate() -> crate::UnityEngine::Vector3;
            inst fn get_collider() -> __il::Gc<crate::UnityEngine::Collider>;
            inst fn get_colliderEntityId() -> crate::UnityEngine::EntityId;
            inst fn get_colliderInstanceID() -> i32;
            inst fn get_distance() -> f32;
            inst fn get_lightmapCoord() -> crate::UnityEngine::Vector2;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_point() -> crate::UnityEngine::Vector3;
            inst fn get_rigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            inst fn get_textureCoord() -> crate::UnityEngine::Vector2;
            inst fn get_textureCoord2() -> crate::UnityEngine::Vector2;
            inst fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_triangleIndex() -> i32;
            inst fn set_barycentricCoordinate(value: crate::UnityEngine::Vector3);
            inst fn set_distance(value: f32);
            inst fn set_normal(value: crate::UnityEngine::Vector3);
            inst fn set_point(value: crate::UnityEngine::Vector3);
        }
    }
}
