use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlyingScoreSpawner")]
cordl_type! {
    #[il2cpp("", "FlyingScoreSpawner", feature = "FlyingScoreSpawner")]
    class FlyingScoreSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IFlyingObjectEffectDidFinishEvent,
        }
        fields {
            pub _flyingScoreEffectPool: __il::Gc<crate::GlobalNamespace::FlyingScoreEffect_Pool>,
            pub _initData: __il::Gc<crate::GlobalNamespace::FlyingScoreSpawner_InitData>,
        }
        types {
            #[cfg(feature = "FlyingScoreSpawner+InitData")]
            pub InitData = crate::GlobalNamespace::FlyingScoreSpawner_InitData;
            #[cfg(feature = "FlyingScoreSpawner+SpawnPosition")]
            pub SpawnPosition = crate::GlobalNamespace::FlyingScoreSpawner_SpawnPosition;
        }
        methods {
            inst fn HandleFlyingObjectEffectDidFinish(flyingObjectEffect: __il::Gc<crate::GlobalNamespace::FlyingObjectEffect>);
            ctor fn New();
            inst fn SpawnFlyingScore(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>, color: crate::UnityEngine::Color);
            inst fn SpawnFlyingScoreNextFrame(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>, color: crate::UnityEngine::Color);
            inst fn SpawnFlyingScoreNextFrameCoroutine(cutScoreBuffer: __il::Gc<crate::GlobalNamespace::IReadonlyCutScoreBuffer>, color: crate::UnityEngine::Color) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FlyingScoreSpawner+InitData")]
cordl_type! {
    #[il2cpp("", "FlyingScoreSpawner/InitData", feature = "FlyingScoreSpawner+InitData")]
    class FlyingScoreSpawner_InitData: __il::Il2CppObject {
        fields {
            pub spawnPosition: crate::GlobalNamespace::FlyingScoreSpawner_SpawnPosition,
        }
        methods {
            ctor fn New(spawnPosition: crate::GlobalNamespace::FlyingScoreSpawner_SpawnPosition);
            inst fn _ctor(spawnPosition: crate::GlobalNamespace::FlyingScoreSpawner_SpawnPosition) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_FlyingScoreSpawner+SpawnPosition")]
cordl_type! {
    #[il2cpp("", "FlyingScoreSpawner/SpawnPosition")]
    enum FlyingScoreSpawner_SpawnPosition: i32 {
        AboveGround = 1i32,
        Underground = 0i32,
    }
}
