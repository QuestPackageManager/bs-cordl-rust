use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_Keyboard_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_Keyboard_t", feature = "OVR+OpenVR+VREvent_Keyboard_t")]
    struct VREvent_Keyboard_t {
        fields {
            pub cNewInput0: u8,
            pub cNewInput1: u8,
            pub cNewInput2: u8,
            pub cNewInput3: u8,
            pub cNewInput4: u8,
            pub cNewInput5: u8,
            pub cNewInput6: u8,
            pub cNewInput7: u8,
            pub uUserValue: u64,
        }
        methods {
            inst fn get_cNewInput() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
