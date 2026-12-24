use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+IMicrophone")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "IMicrophone", feature = "Oculus+Platform+IMicrophone")]
    interface IMicrophone, contract = IMicrophone_Methods {
        methods {
            virtual(0) fn Start();
            virtual(1) fn Stop();
            virtual(2) fn Update() -> __il::Gc<__il::Il2CppArray<f32>>;
        }
    }
}
