#[doc = "Register `TPIU_ENTRY` reader"]
pub type R = crate::R<TpiuEntrySpec>;
#[doc = "Register `TPIU_ENTRY` writer"]
pub type W = crate::W<TpiuEntrySpec>;
#[doc = "Field `ENTRY_PRESENT` reader - Indicates whether there is a valid ROM entry at this location."]
pub type EntryPresentR = crate::BitReader;
#[doc = "Field `FORMAT` reader - Indicates the ROM table entry format"]
pub type FormatR = crate::BitReader;
#[doc = "Field `POWER_DOMAIN_ID_VALID` reader - Indicates whether there is a power domain ID specified in the ROM Table entry"]
pub type PowerDomainIdValidR = crate::BitReader;
#[doc = "Field `RES0_0` reader - Reserved, RES0"]
pub type Res0_0R = crate::BitReader;
#[doc = "Field `POWER_DOMAIN_ID` reader - Indicates the power domain ID of the component. This field is only valid when bit\\[2\\]
of this register is 0b1. Otherwise this field is 0b1."]
pub type PowerDomainIdR = crate::FieldReader;
#[doc = "Field `RES0_1` reader - Reserved, RES0"]
pub type Res0_1R = crate::FieldReader;
#[doc = "Field `BASE_ADDR` reader - Base address for master interface 0. Bit\\[31\\]
is always 0."]
pub type BaseAddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bit 0 - Indicates whether there is a valid ROM entry at this location."]
    #[inline(always)]
    pub fn entry_present(&self) -> EntryPresentR {
        EntryPresentR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Indicates the ROM table entry format"]
    #[inline(always)]
    pub fn format(&self) -> FormatR {
        FormatR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Indicates whether there is a power domain ID specified in the ROM Table entry"]
    #[inline(always)]
    pub fn power_domain_id_valid(&self) -> PowerDomainIdValidR {
        PowerDomainIdValidR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_0(&self) -> Res0_0R {
        Res0_0R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:8 - Indicates the power domain ID of the component. This field is only valid when bit\\[2\\]
of this register is 0b1. Otherwise this field is 0b1."]
    #[inline(always)]
    pub fn power_domain_id(&self) -> PowerDomainIdR {
        PowerDomainIdR::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:11 - Reserved, RES0"]
    #[inline(always)]
    pub fn res0_1(&self) -> Res0_1R {
        Res0_1R::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:31 - Base address for master interface 0. Bit\\[31\\]
is always 0."]
    #[inline(always)]
    pub fn base_addr(&self) -> BaseAddrR {
        BaseAddrR::new((self.bits >> 12) & 0x000f_ffff)
    }
}
impl W {}
#[doc = "Trace Port Interface unit\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tpiu_entry::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tpiu_entry::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TpiuEntrySpec;
impl crate::RegisterSpec for TpiuEntrySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tpiu_entry::R`](R) reader structure"]
impl crate::Readable for TpiuEntrySpec {}
#[doc = "`write(|w| ..)` method takes [`tpiu_entry::W`](W) writer structure"]
impl crate::Writable for TpiuEntrySpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TPIU_ENTRY to value 0xfff4_1002"]
impl crate::Resettable for TpiuEntrySpec {
    const RESET_VALUE: u32 = 0xfff4_1002;
}
