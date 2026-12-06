#[doc = "Register `SETREQMASK` reader"]
pub type R = crate::R<SetreqmaskSpec>;
#[doc = "Register `SETREQMASK` writer"]
pub type W = crate::W<SetreqmaskSpec>;
#[doc = "Field `CHNLS` reader - Returns the burst and single request mask status, or disables the corresponding channel from generating uDMA requests. Read as: Bit \\[Ch\\] = 0: External requests are enabled for channel Ch. Bit \\[Ch\\] = 1: External requests are disabled for channel Ch. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARREQMASK.CHNLS to enable uDMA requests. Bit \\[Ch\\] = 1: Disables uDMA burst request channel \\[Ch\\] and uDMA single request channel \\[Ch\\] input from generating uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect"]
pub type ChnlsR = crate::FieldReader<u16>;
#[doc = "Field `CHNLS` writer - Returns the burst and single request mask status, or disables the corresponding channel from generating uDMA requests. Read as: Bit \\[Ch\\] = 0: External requests are enabled for channel Ch. Bit \\[Ch\\] = 1: External requests are disabled for channel Ch. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARREQMASK.CHNLS to enable uDMA requests. Bit \\[Ch\\] = 1: Disables uDMA burst request channel \\[Ch\\] and uDMA single request channel \\[Ch\\] input from generating uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect"]
pub type ChnlsW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - Returns the burst and single request mask status, or disables the corresponding channel from generating uDMA requests. Read as: Bit \\[Ch\\] = 0: External requests are enabled for channel Ch. Bit \\[Ch\\] = 1: External requests are disabled for channel Ch. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARREQMASK.CHNLS to enable uDMA requests. Bit \\[Ch\\] = 1: Disables uDMA burst request channel \\[Ch\\] and uDMA single request channel \\[Ch\\] input from generating uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect"]
    #[inline(always)]
    pub fn chnls(&self) -> ChnlsR {
        ChnlsR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - Returns the burst and single request mask status, or disables the corresponding channel from generating uDMA requests. Read as: Bit \\[Ch\\] = 0: External requests are enabled for channel Ch. Bit \\[Ch\\] = 1: External requests are disabled for channel Ch. Write as: Bit \\[Ch\\] = 0: No effect. Use the CLEARREQMASK.CHNLS to enable uDMA requests. Bit \\[Ch\\] = 1: Disables uDMA burst request channel \\[Ch\\] and uDMA single request channel \\[Ch\\] input from generating uDMA requests. Writing to a bit where a uDMA channel is not implemented has no effect"]
    #[inline(always)]
    pub fn chnls(&mut self) -> ChnlsW<'_, SetreqmaskSpec> {
        ChnlsW::new(self, 0)
    }
}
#[doc = "Channel Set Request Mask Register.\n\nYou can [`read`](crate::Reg::read) this register and get [`setreqmask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`setreqmask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SetreqmaskSpec;
impl crate::RegisterSpec for SetreqmaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`setreqmask::R`](R) reader structure"]
impl crate::Readable for SetreqmaskSpec {}
#[doc = "`write(|w| ..)` method takes [`setreqmask::W`](W) writer structure"]
impl crate::Writable for SetreqmaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SETREQMASK to value 0"]
impl crate::Resettable for SetreqmaskSpec {}
