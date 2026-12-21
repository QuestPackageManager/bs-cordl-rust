use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+SecureStringHasher")]
cordl_type! {
    #[il2cpp("System.Xml", "SecureStringHasher", feature = "System+Xml+SecureStringHasher")]
    class SecureStringHasher: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<__il::Il2CppString>>,
        }
        fields {
            pub hashCodeRandomizer: i32,
        }
        types {
            #[cfg(feature = "System+Xml+SecureStringHasher+HashCodeOfStringDelegate")]
            pub HashCodeOfStringDelegate = crate::System::Xml::SecureStringHasher_HashCodeOfStringDelegate;
        }
        methods {
            inst fn Equals(x: __il::Gc<__il::Il2CppString>, y: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetHashCode(key: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetHashCodeDelegate() -> __il::Gc<crate::System::Xml::SecureStringHasher_HashCodeOfStringDelegate>;
            static fn GetHashCodeOfString(key: __il::Gc<__il::Il2CppString>, sLen: i32, additionalEntropy: i64) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+SecureStringHasher+HashCodeOfStringDelegate")]
cordl_type! {
    #[il2cpp("System.Xml", "SecureStringHasher/HashCodeOfStringDelegate", feature = "System+Xml+SecureStringHasher+HashCodeOfStringDelegate")]
    class SecureStringHasher_HashCodeOfStringDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(s: __il::Gc<__il::Il2CppString>, sLen: i32, additionalEntropy: i64) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
