#[doc = "Register `CDR` reader"]
pub type R = crate::R<CdrSpec>;
#[doc = "Register `CDR` writer"]
pub type W = crate::W<CdrSpec>;
#[doc = "Field `DATA` reader - When Read: Last RX Data is returned When Written: Data is transferred during TX transaction"]
pub type DataR = crate::FieldReader;
#[doc = "Field `DATA` writer - When Read: Last RX Data is returned When Written: Data is transferred during TX transaction"]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - When Read: Last RX Data is returned When Written: Data is transferred during TX transaction"]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - When Read: Last RX Data is returned When Written: Data is transferred during TX transaction"]
    #[inline(always)]
    #[must_use]
    pub fn data(&mut self) -> DataW<CdrSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Controller data This register contains the data to be transmitted when in the controller transmit state and the data received when in the controller receive state.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cdr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cdr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CdrSpec;
impl crate::RegisterSpec for CdrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cdr::R`](R) reader structure"]
impl crate::Readable for CdrSpec {}
#[doc = "`write(|w| ..)` method takes [`cdr::W`](W) writer structure"]
impl crate::Writable for CdrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CDR to value 0"]
impl crate::Resettable for CdrSpec {
    const RESET_VALUE: u32 = 0;
}
