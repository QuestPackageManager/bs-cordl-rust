use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+RecPlay+PlayerPoseIO")]
cordl_type! {
    #[il2cpp("BeatSaber.RecPlay", "PlayerPoseIO", feature = "BeatSaber+RecPlay+PlayerPoseIO")]
    class PlayerPoseIO: __il::Il2CppObject {
        methods {
            static fn Clamp(s: __il::ByRefMut<crate::System::ReadOnlySpan_1<__il::Il2CppChar>>, start: __il::Il2CppChar, end: __il::Il2CppChar) -> bool;
            static fn DeserializeFromText(text: __il::Gc<__il::Il2CppString>, playerPoseFrames: __il::ByRefMut<crate::BeatSaber::RecPlay::PlayerPoseFrames>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn NextToken(s: __il::ByRefMut<crate::System::ReadOnlySpan_1<__il::Il2CppChar>>) -> crate::System::ReadOnlySpan_1<__il::Il2CppChar>;
            static fn SerializeAsText(frames: crate::BeatSaber::RecPlay::PlayerPoseFrames) -> __il::Gc<__il::Il2CppString>;
            static fn _SerializeAsText_g__WriteFrames_0_0(sb: __il::Gc<crate::System::Text::StringBuilder>, name: __il::Gc<__il::Il2CppString>, frames: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>) = "<SerializeAsText>g__WriteFrames|0_0";
        }
    }
}
