#[doc = "Register `DTBSTAT` reader"]
pub type R = crate::R<DtbstatSpec>;
#[doc = "Field `VAL` reader - This bit field captures the final 16-bit value of DTB signals provided from IOC to DTB device pins."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - This bit field captures the final 16-bit value of DTB signals provided from IOC to DTB device pins."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "DTB status register. This register captures the value of DTBL3 mux layer output.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtbstat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbstatSpec;
impl crate::RegisterSpec for DtbstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtbstat::R`](R) reader structure"]
impl crate::Readable for DtbstatSpec {}
#[doc = "`reset()` method sets DTBSTAT to value 0"]
impl crate::Resettable for DtbstatSpec {
    const RESET_VALUE: u32 = 0;
}
