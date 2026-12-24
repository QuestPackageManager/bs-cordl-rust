use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+TweeningManager")]
cordl_type! {
    #[il2cpp("Tweening", "TweeningManager", feature = "Tweening+TweeningManager")]
    class TweeningManager: crate::UnityEngine::MonoBehaviour, contract = TweeningManager_Methods, marker = UnityObject {
        fields {
            pub _activeTweens: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Tweening::Tween>>>,
            pub _activeTweensSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::Tweening::Tween>>>,
            pub _tweensByOwner: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::Tweening::Tween>>>>>,
            pub _ownerByTween: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Tweening::Tween>, __il::Gc<__il::Il2CppObject>>>,
            pub _reusableTweenHashSets: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::Tweening::Tween>>>>>,
        }
        consts {
            kTweenCapacity: i32 = 512i32;
        }
        methods {
            inst fn AddTween(tween: __il::Gc<crate::Tweening::Tween>, owner: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Tweening::Tween>;
            inst fn AddTweenToDataStructures(tween: __il::Gc<crate::Tweening::Tween>, owner: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn AddTweenToOwnerDictionary(tween: __il::Gc<crate::Tweening::Tween>, owner: __il::Gc<__il::Il2CppObject>);
            abstract(4) fn GetTime() -> f32;
            inst fn KillAllTweens(owner: __il::Gc<__il::Il2CppObject>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn RemoveTweenFromOwnerDictionary(tween: __il::Gc<crate::Tweening::Tween>);
            inst fn RestartTween(tween: __il::Gc<crate::Tweening::Tween>, owner: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Tweening::Tween>;
            inst fn ResumeTween(tween: __il::Gc<crate::Tweening::Tween>, owner: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Tweening::Tween>;
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
