use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+StateMachineBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine", "StateMachineBehaviour", feature = "UnityEngine+StateMachineBehaviour")]
    class StateMachineBehaviour: crate::UnityEngine::ScriptableObject, contract = StateMachineBehaviour_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(11) fn OnStateEnter_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateEnter";
            virtual(4) fn OnStateEnter_Animator_AnimatorStateInfo_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32) = "OnStateEnter";
            virtual(13) fn OnStateExit_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateExit";
            virtual(6) fn OnStateExit_Animator_AnimatorStateInfo_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32) = "OnStateExit";
            virtual(15) fn OnStateIK_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateIK";
            virtual(8) fn OnStateIK_Animator_AnimatorStateInfo_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32) = "OnStateIK";
            virtual(16) fn OnStateMachineEnter_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateMachinePathHash: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateMachineEnter";
            virtual(9) fn OnStateMachineEnter_Animator_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateMachinePathHash: i32) = "OnStateMachineEnter";
            virtual(17) fn OnStateMachineExit_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateMachinePathHash: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateMachineExit";
            virtual(10) fn OnStateMachineExit_Animator_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateMachinePathHash: i32) = "OnStateMachineExit";
            virtual(14) fn OnStateMove_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateMove";
            virtual(7) fn OnStateMove_Animator_AnimatorStateInfo_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32) = "OnStateMove";
            virtual(12) fn OnStateUpdate_AnimatorControllerPlayable1(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32, controller: crate::UnityEngine::Animations::AnimatorControllerPlayable) = "OnStateUpdate";
            virtual(5) fn OnStateUpdate_Animator_AnimatorStateInfo_i32_0(animator: __il::Gc<crate::UnityEngine::Animator>, stateInfo: crate::UnityEngine::AnimatorStateInfo, layerIndex: i32) = "OnStateUpdate";
            inst fn _ctor() = ".ctor";
        }
    }
}
