use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ProfileBlock")]
cordl_type! {
    #[il2cpp("Zenject", "ProfileBlock", feature = "Zenject+ProfileBlock")]
    class ProfileBlock: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose();
            ctor fn New_Il2CppString1(sampleName: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool0(sampleName: __il::Gc<__il::Il2CppString>, rootBlock: bool);
            static fn Start_0() -> __il::Gc<crate::Zenject::ProfileBlock> = "Start";
            static fn Start_Il2CppString3(sampleName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ProfileBlock> = "Start";
            static fn Start_Il2CppString_Il2CppObject2(sampleNameFormat: __il::Gc<__il::Il2CppString>, obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ProfileBlock> = "Start";
            static fn Start_Il2CppString_Il2CppObject_Il2CppObject1(sampleNameFormat: __il::Gc<__il::Il2CppString>, obj1: __il::Gc<__il::Il2CppObject>, obj2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::ProfileBlock> = "Start";
            inst fn _ctor_Il2CppString1(sampleName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool0(sampleName: __il::Gc<__il::Il2CppString>, rootBlock: bool) = ".ctor";
            static fn get_ProfilePattern() -> __il::Gc<crate::System::Text::RegularExpressions::Regex>;
            static fn set_ProfilePattern(value: __il::Gc<crate::System::Text::RegularExpressions::Regex>);
        }
    }
}
