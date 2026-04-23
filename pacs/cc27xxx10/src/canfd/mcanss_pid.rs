#[doc = "Register `MCANSS_PID` reader"]
pub type R = crate::R<McanssPidSpec>;
#[doc = "Field `MINOR` reader - Minor Revision of the MCAN Subsystem"]
pub type MinorR = crate::FieldReader;
#[doc = "Field `CUSTOM` reader - Custom Value"]
pub type CustomR = crate::FieldReader;
#[doc = "Field `MAJOR` reader - Major Revision of the MCAN Subsystem"]
pub type MajorR = crate::FieldReader;
#[doc = "Field `RTL` reader - RTL revision. Will vary depending on release"]
pub type RtlR = crate::FieldReader;
#[doc = "Field `MODULE_ID` reader - Module Identification Number"]
pub type ModuleIdR = crate::FieldReader<u16>;
#[doc = "Field `BU` reader - Business Unit: 0x2 = Processors"]
pub type BuR = crate::FieldReader;
#[doc = "Field `SCHEME` reader - PID Register Scheme"]
pub type SchemeR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - Minor Revision of the MCAN Subsystem"]
    #[inline(always)]
    pub fn minor(&self) -> MinorR {
        MinorR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - Custom Value"]
    #[inline(always)]
    pub fn custom(&self) -> CustomR {
        CustomR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:10 - Major Revision of the MCAN Subsystem"]
    #[inline(always)]
    pub fn major(&self) -> MajorR {
        MajorR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:15 - RTL revision. Will vary depending on release"]
    #[inline(always)]
    pub fn rtl(&self) -> RtlR {
        RtlR::new(((self.bits >> 11) & 0x1f) as u8)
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
#[doc = "MCAN Subsystem Revision Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_pid::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssPidSpec;
impl crate::RegisterSpec for McanssPidSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_pid::R`](R) reader structure"]
impl crate::Readable for McanssPidSpec {}
#[doc = "`reset()` method sets MCANSS_PID to value 0x68e0_4901"]
impl crate::Resettable for McanssPidSpec {
    const RESET_VALUE: u32 = 0x68e0_4901;
}
