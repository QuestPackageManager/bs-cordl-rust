use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentsListModel")]
cordl_type! {
    #[il2cpp("", "EnvironmentsListModel", feature = "EnvironmentsListModel")]
    class EnvironmentsListModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IVerboseLogger,
        }
        fields {
            pub _envInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
            pub _environmentSerializedNames: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>,
            pub _environmentNames: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>,
            pub _envInfoMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>,
        }
        methods {
            inst fn AddEnvironmentNames(envCollection: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>, environmentType: crate::GlobalNamespace::EnvironmentType, selectFn: __il::Gc<crate::System::Func_2<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, __il::Gc<__il::Il2CppString>>>);
            static fn CreateFromAddressables() -> __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>;
            inst fn EnvironmentTypeByCharacteristic(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> crate::GlobalNamespace::EnvironmentType;
            inst fn GetAllEnvironmentInfosWithType(environmentType: crate::GlobalNamespace::EnvironmentType) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>;
            inst fn GetEnvironmentInfoBySerializedName(environmentSerializedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn GetEnvironmentInfoBySerializedNameSafe(environmentSerializedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn GetEnvironmentNamesByCharacteristic(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetEnvironmentSerializedNamesByCharacteristic(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetFirstEnvironmentInfoWithType(environmentType: crate::GlobalNamespace::EnvironmentType) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            inst fn GetLastEnvironmentInfoWithType(environmentType: crate::GlobalNamespace::EnvironmentType) -> __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>;
            ctor fn New(envInfoSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>);
            inst fn _ctor(envInfoSOs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>) = ".ctor";
            inst fn get_environmentInfos() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>>>;
            inst fn get_environmentNames() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            inst fn get_environmentSerializedNames() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::EnvironmentType, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
