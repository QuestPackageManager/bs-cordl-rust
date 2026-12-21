use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+FrameRate")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "FrameRate", feature = "UnityEngine+Playables+FrameRate")]
    struct FrameRate {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::FrameRate>,
        }
        fields {
            pub m_Rate: i32,
        }
        methods {
            static fn DoubleToFrameRate(framerate: f64) -> crate::UnityEngine::Playables::FrameRate;
            inst fn Equals_FrameRate0(other: crate::UnityEngine::Playables::FrameRate) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsValid() -> bool;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(frameRate: u32, drop: bool) = ".ctor";
            inst fn get_dropFrame() -> bool;
            inst fn get_rate() -> f64;
            static fn op_Equality(a: crate::UnityEngine::Playables::FrameRate, b: crate::UnityEngine::Playables::FrameRate) -> bool;
        }
    }
}
