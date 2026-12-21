use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceFallbackManager")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceFallbackManager", feature = "System+Resources+ResourceFallbackManager")]
    class ResourceFallbackManager: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Globalization::CultureInfo>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_startingCulture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub m_neutralResourcesCulture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub m_useParents: bool,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Globalization::CultureInfo>>>;
            ctor fn New(startingCulture: __il::Gc<crate::System::Globalization::CultureInfo>, neutralResourcesCulture: __il::Gc<crate::System::Globalization::CultureInfo>, useParents: bool);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(startingCulture: __il::Gc<crate::System::Globalization::CultureInfo>, neutralResourcesCulture: __il::Gc<crate::System::Globalization::CultureInfo>, useParents: bool) = ".ctor";
        }
    }
}
