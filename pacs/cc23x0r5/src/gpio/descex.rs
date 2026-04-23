#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `NUMDIO` reader - This provides the total number of DIOs supported by GPIO. The number of DIOs supprted is NUMDIO + 1"]
pub type NumdioR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - This provides the total number of DIOs supported by GPIO. The number of DIOs supprted is NUMDIO + 1"]
    #[inline(always)]
    pub fn numdio(&self) -> NumdioR {
        NumdioR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Extended Description Register. This register provides configuration details of the IP to software drivers and end users.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x19"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x19;
}
