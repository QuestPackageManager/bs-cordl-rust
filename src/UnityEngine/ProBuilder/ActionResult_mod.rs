use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ActionResult")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ActionResult", feature = "UnityEngine+ProBuilder+ActionResult")]
    class ActionResult: __il::Il2CppObject {
        fields {
            pub _status_k__BackingField: crate::UnityEngine::ProBuilder::ActionResult_Status,
            pub _notification_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+ActionResult+Status")]
            pub Status = crate::UnityEngine::ProBuilder::ActionResult_Status;
        }
        methods {
            static fn FromBool(success: bool) -> bool;
            ctor fn New(status: crate::UnityEngine::ProBuilder::ActionResult_Status, notification: __il::Gc<__il::Il2CppString>);
            inst fn ToBool() -> bool;
            inst fn _ctor(status: crate::UnityEngine::ProBuilder::ActionResult_Status, notification: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_NoSelection() -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>;
            static fn get_Success() -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>;
            static fn get_UserCanceled() -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>;
            inst fn get_notification() -> __il::Gc<__il::Il2CppString>;
            inst fn get_status() -> crate::UnityEngine::ProBuilder::ActionResult_Status;
            static fn op_Implicit(res: __il::Gc<crate::UnityEngine::ProBuilder::ActionResult>) -> bool;
            inst fn set_notification(value: __il::Gc<__il::Il2CppString>);
            inst fn set_status(value: crate::UnityEngine::ProBuilder::ActionResult_Status);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ActionResult+Status")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ActionResult/Status")]
    enum ActionResult_Status: i32 {
        Canceled = 2i32,
        Failure = 1i32,
        NoChange = 3i32,
        Success = 0i32,
    }
}
