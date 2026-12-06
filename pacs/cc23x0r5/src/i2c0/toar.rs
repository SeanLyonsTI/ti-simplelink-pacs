#[doc = "Register `TOAR` reader"]
pub type R = crate::R<ToarSpec>;
#[doc = "Register `TOAR` writer"]
pub type W = crate::W<ToarSpec>;
#[doc = "Field `OAR` reader - Target own address. This field specifies bits a6 through a0 of the target address."]
pub type OarR = crate::FieldReader;
#[doc = "Field `OAR` writer - Target own address. This field specifies bits a6 through a0 of the target address."]
pub type OarW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
impl R {
    #[doc = "Bits 0:6 - Target own address. This field specifies bits a6 through a0 of the target address."]
    #[inline(always)]
    pub fn oar(&self) -> OarR {
        OarR::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6 - Target own address. This field specifies bits a6 through a0 of the target address."]
    #[inline(always)]
    pub fn oar(&mut self) -> OarW<'_, ToarSpec> {
        OarW::new(self, 0)
    }
}
#[doc = "Target Own Address This register consists of seven address bits that identify this I2C device on the I2C bus.\n\nYou can [`read`](crate::Reg::read) this register and get [`toar::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`toar::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ToarSpec;
impl crate::RegisterSpec for ToarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`toar::R`](R) reader structure"]
impl crate::Readable for ToarSpec {}
#[doc = "`write(|w| ..)` method takes [`toar::W`](W) writer structure"]
impl crate::Writable for ToarSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TOAR to value 0"]
impl crate::Resettable for ToarSpec {}
