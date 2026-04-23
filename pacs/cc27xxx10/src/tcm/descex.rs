#[doc = "Register `DESCEX` reader"]
pub type R = crate::R<DescexSpec>;
#[doc = "Field `GSKCNT` reader - Number of gaskets"]
pub type GskcntR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:8 - Number of gaskets"]
    #[inline(always)]
    pub fn gskcnt(&self) -> GskcntR {
        GskcntR::new((self.bits & 0x01ff) as u16)
    }
}
#[doc = "This register identifies the peripheral and its exact version. This register is strictly read-only. Any write to this register will trigger chip reset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`descex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescexSpec;
impl crate::RegisterSpec for DescexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`descex::R`](R) reader structure"]
impl crate::Readable for DescexSpec {}
#[doc = "`reset()` method sets DESCEX to value 0x29"]
impl crate::Resettable for DescexSpec {
    const RESET_VALUE: u32 = 0x29;
}
