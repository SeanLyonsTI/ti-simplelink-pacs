#[doc = "Register `REQDONE` reader"]
pub type R = crate::R<ReqdoneSpec>;
#[doc = "Register `REQDONE` writer"]
pub type W = crate::W<ReqdoneSpec>;
#[doc = "Field `CHNLS` reader - Reflects the uDMA done status for the given channel, channel \\[Ch\\]. It's a sticky done bit. Unless cleared by writing a 1, it holds the value of 1. Read as: Bit \\[Ch\\] = 0: Request has not completed for channel Ch Bit \\[Ch\\] = 1: Request has completed for the channel Ch Writing a 1 to individual bits would clear the corresponding bit. Write as: Bit \\[Ch\\] = 0: No effect. Bit \\[Ch\\] = 1: The corresponding \\[Ch\\] bit is cleared and is set to 0"]
pub type ChnlsR = crate::FieldReader<u16>;
#[doc = "Field `CHNLS` writer - Reflects the uDMA done status for the given channel, channel \\[Ch\\]. It's a sticky done bit. Unless cleared by writing a 1, it holds the value of 1. Read as: Bit \\[Ch\\] = 0: Request has not completed for channel Ch Bit \\[Ch\\] = 1: Request has completed for the channel Ch Writing a 1 to individual bits would clear the corresponding bit. Write as: Bit \\[Ch\\] = 0: No effect. Bit \\[Ch\\] = 1: The corresponding \\[Ch\\] bit is cleared and is set to 0"]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - Reflects the uDMA done status for the given channel, channel \\[Ch\\]. It's a sticky done bit. Unless cleared by writing a 1, it holds the value of 1. Read as: Bit \\[Ch\\] = 0: Request has not completed for channel Ch Bit \\[Ch\\] = 1: Request has completed for the channel Ch Writing a 1 to individual bits would clear the corresponding bit. Write as: Bit \\[Ch\\] = 0: No effect. Bit \\[Ch\\] = 1: The corresponding \\[Ch\\] bit is cleared and is set to 0"]
    #[inline(always)]
    pub fn chnls(&self) -> ChnlsR {
        ChnlsR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Reflects the uDMA done status for the given channel, channel \\[Ch\\]. It's a sticky done bit. Unless cleared by writing a 1, it holds the value of 1. Read as: Bit \\[Ch\\] = 0: Request has not completed for channel Ch Bit \\[Ch\\] = 1: Request has completed for the channel Ch Writing a 1 to individual bits would clear the corresponding bit. Write as: Bit \\[Ch\\] = 0: No effect. Bit \\[Ch\\] = 1: The corresponding \\[Ch\\] bit is cleared and is set to 0"]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, ReqdoneSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Channel Request Done Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`reqdone::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reqdone::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReqdoneSpec;
impl crate::RegisterSpec for ReqdoneSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reqdone::R`](R) reader structure"]
impl crate::Readable for ReqdoneSpec {}
#[doc = "`write(|w| ..)` method takes [`reqdone::W`](W) writer structure"]
impl crate::Writable for ReqdoneSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REQDONE to value 0"]
impl crate::Resettable for ReqdoneSpec {}
