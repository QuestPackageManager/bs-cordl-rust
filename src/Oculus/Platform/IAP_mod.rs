use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+IAP")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "IAP", feature = "Oculus+Platform+IAP")]
    class IAP: __il::Il2CppObject {
        methods {
            static fn ConsumePurchase(sku: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn GetNextProductListPage(list: __il::Gc<crate::Oculus::Platform::Models::ProductList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ProductList>>>;
            static fn GetNextPurchaseListPage(list: __il::Gc<crate::Oculus::Platform::Models::PurchaseList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PurchaseList>>>;
            static fn GetProductsBySKU(skus: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ProductList>>>;
            static fn GetViewerPurchases() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PurchaseList>>>;
            static fn GetViewerPurchasesDurableCache() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PurchaseList>>>;
            static fn LaunchCheckoutFlow(sku: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Purchase>>>;
        }
    }
}
