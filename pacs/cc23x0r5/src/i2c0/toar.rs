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
    #[must_use]
    pub fn oar(&mut self) -> OarW<ToarSpec> {
        OarW::new(self, 0)
    }
}
#[doc = "Target Own Address This register consists of seven address bits that identify this I2C device on the I2C bus.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`toar::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`toar::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ToarSpec;
impl crate::RegisterSpec for ToarSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`toar::R`](R) reader structure"]
impl crate::Readable for ToarSpec {}
#[doc = "`write(|w| ..)` method takes [`toar::W`](W) writer structure"]
impl crate::Writable for ToarSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TOAR to value 0"]
impl crate::Resettable for ToarSpec {
    const RESET_VALUE: u32 = 0;
}
