#[doc = "Register `MEMRES3` reader"]
pub type R = crate::R<Memres3Spec>;
#[doc = "Field `DATA` reader - If DF = 0, unsigned binary: The conversion results are right aligned. In 10 and 8 bit modes, the unused MSB bits are forced to 0. If DF = 1, 2s-complement format: The conversion results are left aligned. In 10 and 8 bit modes, the unused LSB bits are forced to 0. The data is stored in the right-justified format and is converted to the left-justified 2s-complement format during read back."]
pub type DataR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - If DF = 0, unsigned binary: The conversion results are right aligned. In 10 and 8 bit modes, the unused MSB bits are forced to 0. If DF = 1, 2s-complement format: The conversion results are left aligned. In 10 and 8 bit modes, the unused LSB bits are forced to 0. The data is stored in the right-justified format and is converted to the left-justified 2s-complement format during read back."]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Memory Result Register 3\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`memres3::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Memres3Spec;
impl crate::RegisterSpec for Memres3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`memres3::R`](R) reader structure"]
impl crate::Readable for Memres3Spec {}
#[doc = "`reset()` method sets MEMRES3 to value 0"]
impl crate::Resettable for Memres3Spec {
    const RESET_VALUE: u32 = 0;
}
