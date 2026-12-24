use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ControlPlayableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ControlPlayableAsset", feature = "UnityEngine+Timeline+ControlPlayableAsset")]
    class ControlPlayableAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::IPropertyPreview,
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub sourceGameObject: crate::UnityEngine::ExposedReference_1<__il::Gc<crate::UnityEngine::GameObject>>,
            pub prefabGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub updateParticle: bool,
            pub particleRandomSeed: u32,
            pub updateDirector: bool,
            pub updateITimeControl: bool,
            pub searchHierarchy: bool,
            pub active: bool,
            pub postPlayback: crate::UnityEngine::Timeline::ActivationControlPlayable_PostPlaybackState,
            pub directorOnClipEnd: crate::UnityEngine::Timeline::DirectorControlPlayable_PauseAction,
            pub m_ControlDirectorAsset: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>,
            pub m_Duration: f64,
            pub m_SupportLoop: bool,
            pub _controllingDirectors_k__BackingField: bool,
            pub _controllingParticles_k__BackingField: bool,
        }
        consts {
            k_MaxRandInt: i32 = 10000i32;
        }
        methods {
            static fn CacheSubEmitters(ps: __il::Gc<crate::UnityEngine::ParticleSystem>, subEmitters: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>);
            static fn ConnectMixerAndPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, mixer: crate::UnityEngine::Playables::Playable, playable: crate::UnityEngine::Playables::Playable, portIndex: i32);
            static fn ConnectPlayablesToMixer(graph: crate::UnityEngine::Playables::PlayableGraph, playables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Playables::Playable>>) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateActivationPlayable(root: __il::Gc<crate::UnityEngine::GameObject>, graph: crate::UnityEngine::Playables::PlayableGraph, outplayables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Playables::Playable>>);
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            inst fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            inst fn GetComponent<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::System::Collections::Generic::IList_1<T>>;
            static fn GetControlableScripts(root: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>;
            inst fn GetControllableParticleSystems_GameObject0(go: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ParticleSystem>>> = "GetControllableParticleSystems";
            static fn GetControllableParticleSystems_Transform_ICollection_1_HashSet_1_1(t: __il::Gc<crate::UnityEngine::Transform>, roots: __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>, subEmitters: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>) = "GetControllableParticleSystems";
            ctor fn New();
            inst fn OnEnable();
            static fn PreviewActivation(driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>, objects: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            static fn PreviewDirectors(driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>, directors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>);
            static fn PreviewParticles(driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>, particles: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>);
            static fn PreviewTimeControl(driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>, director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, scripts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            static fn SearchHierarchyAndConnectControlableScripts(controlableScripts: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>, graph: crate::UnityEngine::Playables::PlayableGraph, outplayables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Playables::Playable>>);
            inst fn SearchHierarchyAndConnectDirector(directors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>, graph: crate::UnityEngine::Playables::PlayableGraph, outplayables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Playables::Playable>>, disableSelfReferences: bool);
            inst fn SearchHierarchyAndConnectParticleSystem(particleSystems: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>, graph: crate::UnityEngine::Playables::PlayableGraph, outplayables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Playables::Playable>>);
            inst fn UpdateDurationAndLoopFlag(directors: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Playables::PlayableDirector>>>, particleSystems: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ParticleSystem>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            inst fn get_controllingDirectors() -> bool;
            inst fn get_controllingParticles() -> bool;
            virtual(7) fn get_duration() -> f64;
            inst fn set_controllingDirectors(value: bool);
            inst fn set_controllingParticles(value: bool);
        }
    }
}
