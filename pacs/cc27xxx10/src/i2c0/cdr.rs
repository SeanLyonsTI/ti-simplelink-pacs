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
    pub fn data(&mut self) -> DataW<'_, CdrSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Controller data This register contains the data to be transmitted when in the controller transmit state and the data received when in the controller receive state.\n\nYou can [`read`](crate::Reg::read) this register and get [`cdr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cdr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CdrSpec;
impl crate::RegisterSpec for CdrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cdr::R`](R) reader structure"]
impl crate::Readable for CdrSpec {}
#[doc = "`write(|w| ..)` method takes [`cdr::W`](W) writer structure"]
impl crate::Writable for CdrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CDR to value 0"]
impl crate::Resettable for CdrSpec {}
