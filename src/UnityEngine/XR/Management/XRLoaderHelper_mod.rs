use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRLoaderHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRLoaderHelper", feature = "UnityEngine+XR+Management+XRLoaderHelper")]
    class XRLoaderHelper: crate::UnityEngine::XR::Management::XRLoader, contract = XRLoaderHelper_Methods, marker = UnityObject {
        fields {
            pub m_SubsystemInstanceMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::ISubsystem>>>,
        }
        methods {
            inst fn CreateIntegratedSubsystem<TDescriptor, TSubsystem>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<TDescriptor>>, id: __il::Gc<__il::Il2CppString>);
            inst fn CreateStandaloneSubsystem<TDescriptor, TSubsystem>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<TDescriptor>>, id: __il::Gc<__il::Il2CppString>);
            inst fn CreateSubsystem<TDescriptor, TSubsystem>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<TDescriptor>>, id: __il::Gc<__il::Il2CppString>);
            virtual(7) fn Deinitialize() -> bool;
            inst fn DestroySubsystem<T>();
            virtual(8) fn GetLoadedSubsystem<T>() -> T;
            ctor fn New();
            inst fn StartSubsystem<T>();
            inst fn StopSubsystem<T>();
            inst fn _ctor() = ".ctor";
        }
    }
}
