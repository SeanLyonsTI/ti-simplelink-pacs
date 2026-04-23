#[doc = "Register `MODSTA` reader"]
pub type R = crate::R<ModstaSpec>;
#[doc = "Register `MODSTA` writer"]
pub type W = crate::W<ModstaSpec>;
#[doc = "Field `CRC24BSY` reader - Set if CRC on ProgramROM is busy"]
pub type Crc24bsyR = crate::BitReader;
#[doc = "Field `CRC24OK` reader - Set if CRC on ProgramROM is passes"]
pub type Crc24okR = crate::BitReader;
#[doc = "Field `CRC24ERR` reader - Set if CRC on ProgramROM is fails"]
pub type Crc24errR = crate::BitReader;
#[doc = "Field `FWCKDONE` reader - Set if firmware checks complete"]
pub type FwckdoneR = crate::BitReader;
#[doc = "Field `FWACPTD` reader - Set if firmware is to be executed"]
pub type FwacptdR = crate::BitReader;
#[doc = "Field `FATAL` reader - Set if fatal error occured"]
pub type FatalR = crate::BitReader;
impl R {
    #[doc = "Bit 8 - Set if CRC on ProgramROM is busy"]
    #[inline(always)]
    pub fn crc24bsy(&self) -> Crc24bsyR {
        Crc24bsyR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set if CRC on ProgramROM is passes"]
    #[inline(always)]
    pub fn crc24ok(&self) -> Crc24okR {
        Crc24okR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set if CRC on ProgramROM is fails"]
    #[inline(always)]
    pub fn crc24err(&self) -> Crc24errR {
        Crc24errR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 22 - Set if firmware checks complete"]
    #[inline(always)]
    pub fn fwckdone(&self) -> FwckdoneR {
        FwckdoneR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set if firmware is to be executed"]
    #[inline(always)]
    pub fn fwacptd(&self) -> FwacptdR {
        FwacptdR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 31 - Set if fatal error occured"]
    #[inline(always)]
    pub fn fatal(&self) -> FatalR {
        FatalR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {}
#[doc = "Module Status Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modsta::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modsta::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModstaSpec;
impl crate::RegisterSpec for ModstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modsta::R`](R) reader structure"]
impl crate::Readable for ModstaSpec {}
#[doc = "`write(|w| ..)` method takes [`modsta::W`](W) writer structure"]
impl crate::Writable for ModstaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODSTA to value 0x0100"]
impl crate::Resettable for ModstaSpec {
    const RESET_VALUE: u32 = 0x0100;
}
