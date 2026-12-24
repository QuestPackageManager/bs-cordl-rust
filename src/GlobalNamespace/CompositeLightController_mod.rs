use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeLightController")]
cordl_type! {
    #[il2cpp("", "CompositeLightController", feature = "CompositeLightController")]
    class CompositeLightController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _sets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>>>,
            pub _layout: __il::Gc<crate::GlobalNamespace::CompositeLayoutBase>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _registeredCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>,
            pub _rotationHandlersBySet: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::LightRotationEventHandler>>>>>,
            pub _translationHandlersBySet: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::LightTranslationEventHandler>>>>>,
            pub _floatFxHandlersBySet: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::FloatFxEventHandler>>>>>,
            pub _colorHandlersBySet: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightColorEventHandler>>>>>>>,
            pub _colorBoostBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
        }
        types {
            #[cfg(feature = "CompositeLightController+AxisTargetRegistration")]
            pub AxisTargetRegistration = crate::GlobalNamespace::CompositeLightController_AxisTargetRegistration;
        }
        methods {
            static fn CollectAxisTargets(axisTargets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>, axis: crate::GlobalNamespace::LightAxis, groupId: i32, isRotation: bool, registrationsByTarget: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Transform>, __il::Gc<crate::GlobalNamespace::CompositeLightController_AxisTargetRegistration>>>);
            inst fn HandleColorBoostBeatmapEvent(eventData: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            inst fn HandleColorTargetsChangeBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            inst fn HandleFloatFxChangeBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            inst fn HandleRotationChangeBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>);
            inst fn HandleTranslationChangeBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>);
            inst fn Initialize(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RegisterColorBoostCallbacks(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn RegisterColorTargetsCallbacks(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, set: __il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, handlersByElementId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightColorEventHandler>>>>>);
            inst fn RegisterFloatFxCallbacks(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, set: __il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, handlers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::FloatFxEventHandler>>>);
            inst fn RegisterOneColorHandler(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, lightManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>, bpmController: __il::Gc<crate::GlobalNamespace::IBpmController>, handlersByElementId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightColorEventHandler>>>>>, groupId: i32, elementId: i32);
            inst fn RegisterRotationCallbacks(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, set: __il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>, flags: crate::GlobalNamespace::CompositeModificationFlags, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, handlers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::LightRotationEventHandler>>>);
            inst fn RegisterTranslationCallbacks(beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, set: __il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>, flags: crate::GlobalNamespace::CompositeModificationFlags, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, limits: __il::Gc<crate::GlobalNamespace::LightGroupTranslationLimits>, handlers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::GlobalNamespace::LightTranslationEventHandler>>>);
            inst fn ResolveColor(colorType: crate::GlobalNamespace::EnvironmentColorType, colorBoost: bool, brightness: f32) -> crate::UnityEngine::Color;
            inst fn _ctor() = ".ctor";
            inst fn get_layout() -> __il::Gc<crate::GlobalNamespace::CompositeLayoutBase>;
            inst fn get_sets() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::CompositeLightControllerSet>>>;
        }
    }
}
#[cfg(feature = "cordl_class_CompositeLightController+AxisTargetRegistration")]
cordl_type! {
    #[il2cpp("", "CompositeLightController/AxisTargetRegistration", feature = "CompositeLightController+AxisTargetRegistration")]
    class CompositeLightController_AxisTargetRegistration: __il::Il2CppObject {
        fields {
            pub xTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub yTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub zTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub subtypeIds: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            inst fn AssignAxis(axis: crate::GlobalNamespace::LightAxis, target: __il::Gc<crate::UnityEngine::Transform>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
