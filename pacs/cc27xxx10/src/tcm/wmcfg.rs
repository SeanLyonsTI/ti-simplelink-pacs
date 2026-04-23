#[doc = "Register `WMCFG` reader"]
pub type R = crate::R<WmcfgSpec>;
#[doc = "Register `WMCFG` writer"]
pub type W = crate::W<WmcfgSpec>;
#[doc = "Field `VIMSWM` reader - VIMS Watermark The address from (Flash Main Base Address) to (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13 - 1) is considered secure. The address from (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13) to (Flash Main Last Address) is considered Non-secure."]
pub type VimswmR = crate::FieldReader;
#[doc = "Field `VIMSWM` writer - VIMS Watermark The address from (Flash Main Base Address) to (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13 - 1) is considered secure. The address from (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13) to (Flash Main Last Address) is considered Non-secure."]
pub type VimswmW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `SRAMWM` reader - SRAM Watermark. The address from (SRAM Base Address) to (SRAM Base Address + (SRAMWM + 1)$lt;$lt;10 - 1) is considered secure. The address from (SRAM Base Address + (SRAMWM + 1) $lt;$lt;10) to (SRAM Last Address) is considered Non-secure."]
pub type SramwmR = crate::FieldReader;
#[doc = "Field `SRAMWM` writer - SRAM Watermark. The address from (SRAM Base Address) to (SRAM Base Address + (SRAMWM + 1)$lt;$lt;10 - 1) is considered secure. The address from (SRAM Base Address + (SRAMWM + 1) $lt;$lt;10) to (SRAM Last Address) is considered Non-secure."]
pub type SramwmW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `PAR` reader - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(VIMSWM\\[7:0\\]) PAR\\[30\\]
= ~XOR({\\[VIMSWM\\[9:8\\]\\], SRAMWM\\[15:12\\]}) PAR\\[31\\]
= ~XOR(SRAMWM\\[21:16\\])"]
pub type ParR = crate::FieldReader;
#[doc = "Field `PAR` writer - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(VIMSWM\\[7:0\\]) PAR\\[30\\]
= ~XOR({\\[VIMSWM\\[9:8\\]\\], SRAMWM\\[15:12\\]}) PAR\\[31\\]
= ~XOR(SRAMWM\\[21:16\\])"]
pub type ParW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:6 - VIMS Watermark The address from (Flash Main Base Address) to (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13 - 1) is considered secure. The address from (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13) to (Flash Main Last Address) is considered Non-secure."]
    #[inline(always)]
    pub fn vimswm(&self) -> VimswmR {
        VimswmR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 12:19 - SRAM Watermark. The address from (SRAM Base Address) to (SRAM Base Address + (SRAMWM + 1)$lt;$lt;10 - 1) is considered secure. The address from (SRAM Base Address + (SRAMWM + 1) $lt;$lt;10) to (SRAM Last Address) is considered Non-secure."]
    #[inline(always)]
    pub fn sramwm(&self) -> SramwmR {
        SramwmR::new(((self.bits >> 12) & 0xff) as u8)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(VIMSWM\\[7:0\\]) PAR\\[30\\]
= ~XOR({\\[VIMSWM\\[9:8\\]\\], SRAMWM\\[15:12\\]}) PAR\\[31\\]
= ~XOR(SRAMWM\\[21:16\\])"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:6 - VIMS Watermark The address from (Flash Main Base Address) to (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13 - 1) is considered secure. The address from (Flash Main Base Address + (VIMSWM + 1)$lt;$lt;13) to (Flash Main Last Address) is considered Non-secure."]
    #[inline(always)]
    #[must_use]
    pub fn vimswm(&mut self) -> VimswmW<WmcfgSpec> {
        VimswmW::new(self, 0)
    }
    #[doc = "Bits 12:19 - SRAM Watermark. The address from (SRAM Base Address) to (SRAM Base Address + (SRAMWM + 1)$lt;$lt;10 - 1) is considered secure. The address from (SRAM Base Address + (SRAMWM + 1) $lt;$lt;10) to (SRAM Last Address) is considered Non-secure."]
    #[inline(always)]
    #[must_use]
    pub fn sramwm(&mut self) -> SramwmW<WmcfgSpec> {
        SramwmW::new(self, 12)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\]
= ~XOR(VIMSWM\\[7:0\\]) PAR\\[30\\]
= ~XOR({\\[VIMSWM\\[9:8\\]\\], SRAMWM\\[15:12\\]}) PAR\\[31\\]
= ~XOR(SRAMWM\\[21:16\\])"]
    #[inline(always)]
    #[must_use]
    pub fn par(&mut self) -> ParW<WmcfgSpec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register is used to configure SRAM and VIMS watermark. This register is protected by odd parity bits.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wmcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wmcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WmcfgSpec;
impl crate::RegisterSpec for WmcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wmcfg::R`](R) reader structure"]
impl crate::Readable for WmcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`wmcfg::W`](W) writer structure"]
impl crate::Writable for WmcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets WMCFG to value 0xc00f_f07f"]
impl crate::Resettable for WmcfgSpec {
    const RESET_VALUE: u32 = 0xc00f_f07f;
}
