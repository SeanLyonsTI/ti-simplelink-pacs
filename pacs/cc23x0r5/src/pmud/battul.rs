#[doc = "Register `BATTUL` reader"]
pub type R = crate::R<BattulSpec>;
#[doc = "Register `BATTUL` writer"]
pub type W = crate::W<BattulSpec>;
#[doc = "Field `FRAC` reader - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
pub type FracR = crate::FieldReader;
#[doc = "Field `FRAC` writer - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
pub type FracW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `INT` reader - Integer part: Total battery voltage = INT + FRAC (integer and fractional part) 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
pub type IntR = crate::FieldReader;
#[doc = "Field `INT` writer - Integer part: Total battery voltage = INT + FRAC (integer and fractional part) 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
pub type IntW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:7 - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
    #[inline(always)]
    pub fn frac(&self) -> FracR {
        FracR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Integer part: Total battery voltage = INT + FRAC (integer and fractional part) 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
    #[inline(always)]
    pub fn int(&self) -> IntR {
        IntR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
    #[inline(always)]
    #[must_use]
    pub fn frac(&mut self) -> FracW<BattulSpec> {
        FracW::new(self, 0)
    }
    #[doc = "Bits 8:10 - Integer part: Total battery voltage = INT + FRAC (integer and fractional part) 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
    #[inline(always)]
    #[must_use]
    pub fn int(&mut self) -> IntW<BattulSpec> {
        IntW::new(self, 8)
    }
}
#[doc = "Battery Upper Limit Total battery voltage = INT + FRAC It is a sum of integer and fractional parts\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`battul::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`battul::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BattulSpec;
impl crate::RegisterSpec for BattulSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`battul::R`](R) reader structure"]
impl crate::Readable for BattulSpec {}
#[doc = "`write(|w| ..)` method takes [`battul::W`](W) writer structure"]
impl crate::Writable for BattulSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets BATTUL to value 0x07ff"]
impl crate::Resettable for BattulSpec {
    const RESET_VALUE: u32 = 0x07ff;
}
