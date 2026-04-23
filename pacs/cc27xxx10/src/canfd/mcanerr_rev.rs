#[doc = "Register `MCANERR_REV` reader"]
pub type R = crate::R<McanerrRevSpec>;
#[doc = "Field `REVMIN` reader - Minor Revision of the Error Aggregator"]
pub type RevminR = crate::FieldReader;
#[doc = "Field `REVCUSTOM` reader - Custom Revision of the Error Aggregator"]
pub type RevcustomR = crate::FieldReader;
#[doc = "Field `REVMAJ` reader - Major Revision of the Error Aggregator"]
pub type RevmajR = crate::FieldReader;
#[doc = "Field `REVRTL` reader - RTL revision. Will vary depending on release"]
pub type RevrtlR = crate::FieldReader;
#[doc = "Field `MODULE_ID` reader - Module Identification Number"]
pub type ModuleIdR = crate::FieldReader<u16>;
#[doc = "Field `BU` reader - Business Unit: 0x2 = Processors"]
pub type BuR = crate::FieldReader;
#[doc = "Field `SCHEME` reader - PID Register Scheme"]
pub type SchemeR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - Minor Revision of the Error Aggregator"]
    #[inline(always)]
    pub fn revmin(&self) -> RevminR {
        RevminR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - Custom Revision of the Error Aggregator"]
    #[inline(always)]
    pub fn revcustom(&self) -> RevcustomR {
        RevcustomR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:10 - Major Revision of the Error Aggregator"]
    #[inline(always)]
    pub fn revmaj(&self) -> RevmajR {
        RevmajR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:15 - RTL revision. Will vary depending on release"]
    #[inline(always)]
    pub fn revrtl(&self) -> RevrtlR {
        RevrtlR::new(((self.bits >> 11) & 0x1f) as u8)
    }
    #[doc = "Bits 16:27 - Module Identification Number"]
    #[inline(always)]
    pub fn module_id(&self) -> ModuleIdR {
        ModuleIdR::new(((self.bits >> 16) & 0x0fff) as u16)
    }
    #[doc = "Bits 28:29 - Business Unit: 0x2 = Processors"]
    #[inline(always)]
    pub fn bu(&self) -> BuR {
        BuR::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - PID Register Scheme"]
    #[inline(always)]
    pub fn scheme(&self) -> SchemeR {
        SchemeR::new(((self.bits >> 30) & 3) as u8)
    }
}
#[doc = "MCAN Error Aggregator Revision Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_rev::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrRevSpec;
impl crate::RegisterSpec for McanerrRevSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_rev::R`](R) reader structure"]
impl crate::Readable for McanerrRevSpec {}
#[doc = "`reset()` method sets MCANERR_REV to value 0x66a0_ea00"]
impl crate::Resettable for McanerrRevSpec {
    const RESET_VALUE: u32 = 0x66a0_ea00;
}
