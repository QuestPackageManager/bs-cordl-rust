use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+AbstractEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "AbstractEventData", feature = "UnityEngine+EventSystems+AbstractEventData")]
    class AbstractEventData: __il::Il2CppObject, contract = AbstractEventData_Methods {
        fields {
            pub m_Used: bool,
        }
        methods {
            ctor fn New();
            virtual(4) fn Reset();
            virtual(5) fn Use();
            inst fn _ctor() = ".ctor";
            virtual(6) fn get_used() -> bool;
        }
    }
}
