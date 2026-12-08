#[doc = "Register `TXFHDR16` writer"]
pub type W = crate::W<Txfhdr16Spec>;
#[doc = "Field `DATA` writer - This field can be used to write two bytes of header data into the TXFIFO."]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl W {
    #[doc = "Bits 0:31 - This field can be used to write two bytes of header data into the TXFIFO."]
    #[inline(always)]
    pub fn data(&mut self) -> DataW<'_, Txfhdr16Spec> {
        DataW::new(self, 0)
    }
}
#[doc = "Header update register for 16 bits of data into the TXFIFO.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`txfhdr16::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Txfhdr16Spec;
impl crate::RegisterSpec for Txfhdr16Spec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`txfhdr16::W`](W) writer structure"]
impl crate::Writable for Txfhdr16Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TXFHDR16 to value 0"]
impl crate::Resettable for Txfhdr16Spec {}
