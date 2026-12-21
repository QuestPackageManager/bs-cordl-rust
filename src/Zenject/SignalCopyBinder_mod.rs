use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalCopyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "SignalCopyBinder", feature = "Zenject+SignalCopyBinder")]
    class SignalCopyBinder: __il::Il2CppObject {
        fields {
            pub _bindInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::BindInfo>>>,
        }
        methods {
            inst fn AddCopyBindInfo(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn CopyIntoAllSubContainers();
            inst fn CopyIntoDirectSubContainers();
            inst fn MoveIntoAllSubContainers();
            inst fn MoveIntoDirectSubContainers();
            ctor fn New_0();
            ctor fn New_BindInfo1(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn SetInheritanceMethod(method: crate::Zenject::BindingInheritanceMethods);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_BindInfo1(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
