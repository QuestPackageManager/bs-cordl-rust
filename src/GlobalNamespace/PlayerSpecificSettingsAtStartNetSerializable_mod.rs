use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSpecificSettingsAtStartNetSerializable")]
cordl_type! {
    #[il2cpp("", "PlayerSpecificSettingsAtStartNetSerializable", feature = "PlayerSpecificSettingsAtStartNetSerializable")]
    class PlayerSpecificSettingsAtStartNetSerializable: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _activePlayerSpecificSettingsAtGameStart_k__BackingField: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>,
            pub _activePlayersAtGameStart: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>,
        }
        methods {
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            ctor fn New_0();
            ctor fn New_List_1_1(activePlayerSpecificSettingsAtGameStart: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_List_1_1(activePlayerSpecificSettingsAtGameStart: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>) = ".ctor";
            inst fn get_activePlayerSpecificSettingsAtGameStart() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>;
            inst fn get_activePlayersAtGameStart() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>>>;
            inst fn set_activePlayerSpecificSettingsAtGameStart(value: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::PlayerSpecificSettingsNetSerializable>>>);
        }
    }
}
