use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+SettingStrings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "SettingStrings", feature = "BeatSaber+Settings+SettingStrings")]
    class SettingStrings: __il::Il2CppObject {
        methods {
            static fn AppendProperty<T>(sb: __il::Gc<crate::System::Text::StringBuilder>, name: __il::Gc<__il::Il2CppString>, value: T);
            static fn Decode(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, text: __il::Gc<__il::Il2CppString>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn Encode(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, stream: __il::Gc<crate::System::Text::StringBuilder>);
            static fn IsPureWhiteSpace(property: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> bool;
            static fn ReadBool(name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::ByRefMut<bool>, err: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadEnum<T>(name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::ByRefMut<T>, err: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadFloat(name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::ByRefMut<f32>, err: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadInt(name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::ByRefMut<i32>, err: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadProperties(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, text: __il::Gc<__il::Il2CppString>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadProperty(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, name: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadPropertyLine(settings: __il::ByRefMut<crate::BeatSaber::Settings::Settings>, property: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn ReadString(_cordl__: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, err: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn WriteProperties(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, text: __il::Gc<crate::System::Text::StringBuilder>);
        }
    }
}
