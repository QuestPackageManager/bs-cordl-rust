use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameSettingsCommand")]
cordl_type! {
    #[il2cpp("", "GameSettingsCommand", feature = "GameSettingsCommand")]
    class GameSettingsCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _setting: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _value: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _apply: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
            pub PropertyGetters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>>>,
            pub PropertySetters: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppString>, bool>>>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn GetPropertyString(propertyName: __il::Gc<__il::Il2CppString>, propertyValue: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn SaveSettingsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SetPropertyValue(propertyName: __il::Gc<__il::Il2CppString>, propertyValue: __il::Gc<__il::Il2CppString>, log: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn SetValue<T>(text: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<T>) -> bool;
            static fn ToString<T>(value: __il::ByRef<T>) -> __il::Gc<__il::Il2CppString>;
            inst fn _Initialize_b__12_0() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_0";
            inst fn _Initialize_b__12_1() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_1";
            inst fn _Initialize_b__12_10() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_10";
            inst fn _Initialize_b__12_100(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_100";
            inst fn _Initialize_b__12_101(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_101";
            inst fn _Initialize_b__12_102(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_102";
            inst fn _Initialize_b__12_103(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_103";
            inst fn _Initialize_b__12_104(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_104";
            inst fn _Initialize_b__12_105(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_105";
            inst fn _Initialize_b__12_106(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_106";
            inst fn _Initialize_b__12_107(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_107";
            inst fn _Initialize_b__12_108(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_108";
            inst fn _Initialize_b__12_109(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_109";
            inst fn _Initialize_b__12_11() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_11";
            inst fn _Initialize_b__12_110(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_110";
            inst fn _Initialize_b__12_111(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_111";
            inst fn _Initialize_b__12_112(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_112";
            inst fn _Initialize_b__12_113(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_113";
            inst fn _Initialize_b__12_114(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_114";
            inst fn _Initialize_b__12_115(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_115";
            inst fn _Initialize_b__12_116(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_116";
            inst fn _Initialize_b__12_117(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_117";
            inst fn _Initialize_b__12_118(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_118";
            inst fn _Initialize_b__12_119(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_119";
            inst fn _Initialize_b__12_12() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_12";
            inst fn _Initialize_b__12_120(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_120";
            inst fn _Initialize_b__12_121(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_121";
            inst fn _Initialize_b__12_122(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_122";
            inst fn _Initialize_b__12_13() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_13";
            inst fn _Initialize_b__12_14() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_14";
            inst fn _Initialize_b__12_15() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_15";
            inst fn _Initialize_b__12_16() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_16";
            inst fn _Initialize_b__12_17() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_17";
            inst fn _Initialize_b__12_18() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_18";
            inst fn _Initialize_b__12_19() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_19";
            inst fn _Initialize_b__12_2() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_2";
            inst fn _Initialize_b__12_20() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_20";
            inst fn _Initialize_b__12_21() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_21";
            inst fn _Initialize_b__12_22() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_22";
            inst fn _Initialize_b__12_23() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_23";
            inst fn _Initialize_b__12_24() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_24";
            inst fn _Initialize_b__12_25() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_25";
            inst fn _Initialize_b__12_26() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_26";
            inst fn _Initialize_b__12_27() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_27";
            inst fn _Initialize_b__12_28() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_28";
            inst fn _Initialize_b__12_29() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_29";
            inst fn _Initialize_b__12_3() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_3";
            inst fn _Initialize_b__12_30() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_30";
            inst fn _Initialize_b__12_31() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_31";
            inst fn _Initialize_b__12_32() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_32";
            inst fn _Initialize_b__12_33() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_33";
            inst fn _Initialize_b__12_34() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_34";
            inst fn _Initialize_b__12_35() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_35";
            inst fn _Initialize_b__12_36() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_36";
            inst fn _Initialize_b__12_37() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_37";
            inst fn _Initialize_b__12_38() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_38";
            inst fn _Initialize_b__12_39() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_39";
            inst fn _Initialize_b__12_4() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_4";
            inst fn _Initialize_b__12_40() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_40";
            inst fn _Initialize_b__12_41() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_41";
            inst fn _Initialize_b__12_42() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_42";
            inst fn _Initialize_b__12_43() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_43";
            inst fn _Initialize_b__12_44() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_44";
            inst fn _Initialize_b__12_45() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_45";
            inst fn _Initialize_b__12_46() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_46";
            inst fn _Initialize_b__12_47() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_47";
            inst fn _Initialize_b__12_48() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_48";
            inst fn _Initialize_b__12_49() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_49";
            inst fn _Initialize_b__12_5() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_5";
            inst fn _Initialize_b__12_50() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_50";
            inst fn _Initialize_b__12_51() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_51";
            inst fn _Initialize_b__12_52() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_52";
            inst fn _Initialize_b__12_53() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_53";
            inst fn _Initialize_b__12_54() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_54";
            inst fn _Initialize_b__12_55() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_55";
            inst fn _Initialize_b__12_56() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_56";
            inst fn _Initialize_b__12_57() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_57";
            inst fn _Initialize_b__12_58() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_58";
            inst fn _Initialize_b__12_59() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_59";
            inst fn _Initialize_b__12_6() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_6";
            inst fn _Initialize_b__12_60() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_60";
            inst fn _Initialize_b__12_61(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_61";
            inst fn _Initialize_b__12_62(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_62";
            inst fn _Initialize_b__12_63(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_63";
            inst fn _Initialize_b__12_64(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_64";
            inst fn _Initialize_b__12_65(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_65";
            inst fn _Initialize_b__12_66(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_66";
            inst fn _Initialize_b__12_67(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_67";
            inst fn _Initialize_b__12_68(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_68";
            inst fn _Initialize_b__12_69(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_69";
            inst fn _Initialize_b__12_7() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_7";
            inst fn _Initialize_b__12_70(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_70";
            inst fn _Initialize_b__12_71(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_71";
            inst fn _Initialize_b__12_72(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_72";
            inst fn _Initialize_b__12_73(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_73";
            inst fn _Initialize_b__12_74(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_74";
            inst fn _Initialize_b__12_75(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_75";
            inst fn _Initialize_b__12_76(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_76";
            inst fn _Initialize_b__12_77(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_77";
            inst fn _Initialize_b__12_78(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_78";
            inst fn _Initialize_b__12_79(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_79";
            inst fn _Initialize_b__12_8() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_8";
            inst fn _Initialize_b__12_80(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_80";
            inst fn _Initialize_b__12_81(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_81";
            inst fn _Initialize_b__12_82(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_82";
            inst fn _Initialize_b__12_83(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_83";
            inst fn _Initialize_b__12_84(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_84";
            inst fn _Initialize_b__12_85(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_85";
            inst fn _Initialize_b__12_86(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_86";
            inst fn _Initialize_b__12_87(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_87";
            inst fn _Initialize_b__12_88(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_88";
            inst fn _Initialize_b__12_89(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_89";
            inst fn _Initialize_b__12_9() -> __il::Gc<__il::Il2CppString> = "<Initialize>b__12_9";
            inst fn _Initialize_b__12_90(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_90";
            inst fn _Initialize_b__12_91(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_91";
            inst fn _Initialize_b__12_92(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_92";
            inst fn _Initialize_b__12_93(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_93";
            inst fn _Initialize_b__12_94(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_94";
            inst fn _Initialize_b__12_95(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_95";
            inst fn _Initialize_b__12_96(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_96";
            inst fn _Initialize_b__12_97(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_97";
            inst fn _Initialize_b__12_98(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_98";
            inst fn _Initialize_b__12_99(value: __il::Gc<__il::Il2CppString>) -> bool = "<Initialize>b__12_99";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
