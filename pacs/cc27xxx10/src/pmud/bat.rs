#[doc = "Register `BAT` reader"]
pub type R = crate::R<BatSpec>;
#[doc = "Field `FRAC` reader - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
pub type FracR = crate::FieldReader;
#[doc = "Field `INT` reader - Integer part: 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
pub type IntR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Fractional part, standard binary fractional encoding. 0x00: .0V ... 0x20: 1/8 = .125V 0x40: 1/4 = .25V 0x80: 1/2 = .5V ... 0xA0: 1/2 + 1/8 = .625V ... 0xFF: 1/2 + 1/4 + 1/8 + ... + 1/256 = 0.99V"]
    #[inline(always)]
    pub fn frac(&self) -> FracR {
        FracR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Integer part: 0x0: Battery voltage = 0V + fractional part ... 0x3: Battery voltage = 3V + fractional part 0x4: Battery voltage = 4V + fractional part"]
    #[inline(always)]
    pub fn int(&self) -> IntR {
        IntR::new(((self.bits >> 8) & 7) as u8)
    }
}
#[doc = "Last Measured Battery Voltage This register should be read when BATUPD.STA = 1\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`bat::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BatSpec;
impl crate::RegisterSpec for BatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bat::R`](R) reader structure"]
impl crate::Readable for BatSpec {}
#[doc = "`reset()` method sets BAT to value 0"]
impl crate::Resettable for BatSpec {
    const RESET_VALUE: u32 = 0;
}
