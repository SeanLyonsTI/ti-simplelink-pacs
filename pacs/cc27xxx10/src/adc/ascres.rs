#[doc = "Register `ASCRES` reader"]
pub type R = crate::R<AscresSpec>;
#[doc = "Field `DATA` reader - Result of ADC ad-hoc single conversion. If DF = 0, unsigned binary: The conversion result is right aligned. In 10 and 8 bit modes, the unused MSB bits are forced to 0. If DF = 1, 2s-complement format: The conversion result is left aligned. In 10 and 8 bit modes, the unused LSB bits are forced to 0. The data is stored in the right-justified format and is converted to the left-justified 2s-complement format during read back."]
pub type DataR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Result of ADC ad-hoc single conversion. If DF = 0, unsigned binary: The conversion result is right aligned. In 10 and 8 bit modes, the unused MSB bits are forced to 0. If DF = 1, 2s-complement format: The conversion result is left aligned. In 10 and 8 bit modes, the unused LSB bits are forced to 0. The data is stored in the right-justified format and is converted to the left-justified 2s-complement format during read back."]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "ASC result register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ascres::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AscresSpec;
impl crate::RegisterSpec for AscresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ascres::R`](R) reader structure"]
impl crate::Readable for AscresSpec {}
#[doc = "`reset()` method sets ASCRES to value 0"]
impl crate::Resettable for AscresSpec {
    const RESET_VALUE: u32 = 0;
}
