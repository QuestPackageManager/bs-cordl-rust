use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalProjector")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalProjector", feature = "UnityEngine+Rendering+Universal+DecalProjector")]
    class DecalProjector: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub _decalEntity_k__BackingField: crate::UnityEngine::Rendering::Universal::DecalEntity,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_DrawDistance: f32,
            pub m_FadeScale: f32,
            pub m_StartAngleFade: f32,
            pub m_EndAngleFade: f32,
            pub m_UVScale: crate::UnityEngine::Vector2,
            pub m_UVBias: crate::UnityEngine::Vector2,
            pub m_RenderingLayerMask: crate::UnityEngine::RenderingLayerMask,
            pub m_ScaleMode: crate::UnityEngine::Rendering::Universal::DecalScaleMode,
            pub m_Offset: crate::UnityEngine::Vector3,
            pub m_Size: crate::UnityEngine::Vector3,
            pub m_FadeFactor: f32,
            pub m_OldMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_OldDrawDistance: f32,
            pub m_OldFadeScale: f32,
            pub m_OldStartAngleFade: f32,
            pub m_OldEndAngleFade: f32,
            pub m_OldUVScale: crate::UnityEngine::Vector2,
            pub m_OldUVBias: crate::UnityEngine::Vector2,
            pub m_OldScaleMode: crate::UnityEngine::Rendering::Universal::DecalScaleMode,
            pub m_OldOffset: crate::UnityEngine::Vector3,
            pub m_OldSize: crate::UnityEngine::Vector3,
            pub m_OldFadeFactor: f32,
            pub version: crate::UnityEngine::Rendering::Universal::DecalProjector_Version,
            pub m_DecalLayerMask: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalProjector+DecalProjectorAction")]
            pub DecalProjectorAction = crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalProjector+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::DecalProjector_Version;
        }
        methods {
            inst fn InitMaterial();
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn OnDidApplyAnimationProperties();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            static fn UpdateAllDecalProperties();
            inst fn _ctor() = ".ctor";
            static fn add_onAllDecalPropertyChange(value: __il::Gc<crate::System::Action>);
            static fn add_onDecalAdd(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn add_onDecalMaterialChange(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn add_onDecalPropertyChange(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn add_onDecalRemove(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            inst fn get_decalEntity() -> crate::UnityEngine::Rendering::Universal::DecalEntity;
            inst fn get_decalOffset() -> crate::UnityEngine::Vector3;
            inst fn get_decalSize() -> crate::UnityEngine::Vector3;
            static fn get_defaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_drawDistance() -> f32;
            inst fn get_effectiveScale() -> crate::UnityEngine::Vector3;
            inst fn get_endAngleFade() -> f32;
            inst fn get_fadeFactor() -> f32;
            inst fn get_fadeScale() -> f32;
            static fn get_isSupported() -> bool;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_pivot() -> crate::UnityEngine::Vector3;
            inst fn get_renderingLayerMask() -> crate::UnityEngine::RenderingLayerMask;
            inst fn get_scaleMode() -> crate::UnityEngine::Rendering::Universal::DecalScaleMode;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            inst fn get_startAngleFade() -> f32;
            inst fn get_uvBias() -> crate::UnityEngine::Vector2;
            inst fn get_uvScale() -> crate::UnityEngine::Vector2;
            inst fn get_uvScaleBias() -> crate::UnityEngine::Vector4;
            static fn remove_onAllDecalPropertyChange(value: __il::Gc<crate::System::Action>);
            static fn remove_onDecalAdd(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn remove_onDecalMaterialChange(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn remove_onDecalPropertyChange(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            static fn remove_onDecalRemove(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector_DecalProjectorAction>);
            inst fn set_decalEntity(value: crate::UnityEngine::Rendering::Universal::DecalEntity);
            static fn set_defaultMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_drawDistance(value: f32);
            inst fn set_endAngleFade(value: f32);
            inst fn set_fadeFactor(value: f32);
            inst fn set_fadeScale(value: f32);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_pivot(value: crate::UnityEngine::Vector3);
            inst fn set_renderingLayerMask(value: crate::UnityEngine::RenderingLayerMask);
            inst fn set_scaleMode(value: crate::UnityEngine::Rendering::Universal::DecalScaleMode);
            inst fn set_size(value: crate::UnityEngine::Vector3);
            inst fn set_startAngleFade(value: f32);
            inst fn set_uvBias(value: crate::UnityEngine::Vector2);
            inst fn set_uvScale(value: crate::UnityEngine::Vector2);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalProjector+DecalProjectorAction")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalProjector/DecalProjectorAction", feature = "UnityEngine+Rendering+Universal+DecalProjector+DecalProjectorAction")]
    class DecalProjector_DecalProjectorAction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(decalProjector: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalProjector>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalProjector+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalProjector/Version")]
    enum DecalProjector_Version: i32 {
        Count = 2i32,
        Initial = 0i32,
        RenderingLayerMask = 1i32,
    }
}
