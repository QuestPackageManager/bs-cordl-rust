use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpriteAsyncLoader")]
cordl_type! {
    #[il2cpp("", "SpriteAsyncLoader", feature = "SpriteAsyncLoader")]
    class SpriteAsyncLoader: __il::Il2CppObject {
        fields {
            pub _lruCache: __il::Gc<crate::BGLib::DotnetExtension::Collections::LRUCache_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _referenceCountingCache: __il::Gc<crate::GlobalNamespace::ReferenceCountingCache_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>>>,
            pub _loadFunc: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>>>,
            pub _destroyFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Sprite>>>,
        }
        methods {
            inst fn ClearCache();
            static fn DestroySprite(sprite: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn DestroySpriteTask(spriteTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>);
            inst fn HandleItemWillBeRemovedFromCache(path: __il::Gc<__il::Il2CppString>, _cordl__: __il::Gc<__il::Il2CppString>);
            inst fn LoadSpriteAsync(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>;
            ctor fn New(loadFunc: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>>>, destroyFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Sprite>>>, cacheSize: i32);
            inst fn UnloadSprite_IReferenceCountingCache_2_Il2CppString1(cache: __il::Gc<crate::GlobalNamespace::IReferenceCountingCache_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>>>, path: __il::Gc<__il::Il2CppString>) = "UnloadSprite";
            inst fn UnloadSprite_Il2CppString0(path: __il::Gc<__il::Il2CppString>) = "UnloadSprite";
            inst fn _ctor(loadFunc: __il::Gc<crate::System::Func_3<__il::Gc<__il::Il2CppString>, crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>>>, destroyFunc: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Sprite>>>, cacheSize: i32) = ".ctor";
        }
    }
}
