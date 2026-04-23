#[doc = "Register `FMTCFG` reader"]
pub type R = crate::R<FmtcfgSpec>;
#[doc = "Register `FMTCFG` writer"]
pub type W = crate::W<FmtcfgSpec>;
#[doc = "Field `WORDLEN` reader - Number of bits per word (8-24): In single-phase format, this is the exact number of bits per word. In dual-phase format, this is the maximum number of bits per word. Values below 8 and above 24 give undefined behavior. Data written to memory is always aligned to 16 or 24 bits as defined by MEMLEN32. Bit widths that differ from this alignment will either be truncated or zero padded."]
pub type WordlenR = crate::FieldReader;
#[doc = "Field `WORDLEN` writer - Number of bits per word (8-24): In single-phase format, this is the exact number of bits per word. In dual-phase format, this is the maximum number of bits per word. Values below 8 and above 24 give undefined behavior. Data written to memory is always aligned to 16 or 24 bits as defined by MEMLEN32. Bit widths that differ from this alignment will either be truncated or zero padded."]
pub type WordlenW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "This field selects between dual-phase or single-phase format\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dualphase {
    #[doc = "1: Dual-phase: I2S, LJF and RJF formats"]
    Dualphase = 1,
    #[doc = "0: Single-phase: DSP format"]
    Singlephase = 0,
}
impl From<Dualphase> for bool {
    #[inline(always)]
    fn from(variant: Dualphase) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DUALPHASE` reader - This field selects between dual-phase or single-phase format"]
pub type DualphaseR = crate::BitReader<Dualphase>;
impl DualphaseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dualphase {
        match self.bits {
            true => Dualphase::Dualphase,
            false => Dualphase::Singlephase,
        }
    }
    #[doc = "Dual-phase: I2S, LJF and RJF formats"]
    #[inline(always)]
    pub fn is_dualphase(&self) -> bool {
        *self == Dualphase::Dualphase
    }
    #[doc = "Single-phase: DSP format"]
    #[inline(always)]
    pub fn is_singlephase(&self) -> bool {
        *self == Dualphase::Singlephase
    }
}
#[doc = "Field `DUALPHASE` writer - This field selects between dual-phase or single-phase format"]
pub type DualphaseW<'a, REG> = crate::BitWriter<'a, REG, Dualphase>;
impl<'a, REG> DualphaseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Dual-phase: I2S, LJF and RJF formats"]
    #[inline(always)]
    pub fn dualphase(self) -> &'a mut crate::W<REG> {
        self.variant(Dualphase::Dualphase)
    }
    #[doc = "Single-phase: DSP format"]
    #[inline(always)]
    pub fn singlephase(self) -> &'a mut crate::W<REG> {
        self.variant(Dualphase::Singlephase)
    }
}
#[doc = "This field configures the sample edge/ transfer edge of data (and WCLK) on BCLK\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Smpledge {
    #[doc = "1: Data is sampled on the positive edge and clocked out on the negative edge."]
    Posedge = 1,
    #[doc = "0: Data is sampled on the negative edge and clocked out on the positive edge."]
    Negedge = 0,
}
impl From<Smpledge> for bool {
    #[inline(always)]
    fn from(variant: Smpledge) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SMPLEDGE` reader - This field configures the sample edge/ transfer edge of data (and WCLK) on BCLK"]
pub type SmpledgeR = crate::BitReader<Smpledge>;
impl SmpledgeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Smpledge {
        match self.bits {
            true => Smpledge::Posedge,
            false => Smpledge::Negedge,
        }
    }
    #[doc = "Data is sampled on the positive edge and clocked out on the negative edge."]
    #[inline(always)]
    pub fn is_posedge(&self) -> bool {
        *self == Smpledge::Posedge
    }
    #[doc = "Data is sampled on the negative edge and clocked out on the positive edge."]
    #[inline(always)]
    pub fn is_negedge(&self) -> bool {
        *self == Smpledge::Negedge
    }
}
#[doc = "Field `SMPLEDGE` writer - This field configures the sample edge/ transfer edge of data (and WCLK) on BCLK"]
pub type SmpledgeW<'a, REG> = crate::BitWriter<'a, REG, Smpledge>;
impl<'a, REG> SmpledgeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Data is sampled on the positive edge and clocked out on the negative edge."]
    #[inline(always)]
    pub fn posedge(self) -> &'a mut crate::W<REG> {
        self.variant(Smpledge::Posedge)
    }
    #[doc = "Data is sampled on the negative edge and clocked out on the positive edge."]
    #[inline(always)]
    pub fn negedge(self) -> &'a mut crate::W<REG> {
        self.variant(Smpledge::Negedge)
    }
}
#[doc = "This register configures the size of each word stored to or loaded from memory\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memlen32 {
    #[doc = "1: 32-bit(one 32-bit access per sample)"]
    En = 1,
    #[doc = "0: 16-bit (one 16 bit access per sample)"]
    Dis = 0,
}
impl From<Memlen32> for bool {
    #[inline(always)]
    fn from(variant: Memlen32) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMLEN32` reader - This register configures the size of each word stored to or loaded from memory"]
pub type Memlen32R = crate::BitReader<Memlen32>;
impl Memlen32R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memlen32 {
        match self.bits {
            true => Memlen32::En,
            false => Memlen32::Dis,
        }
    }
    #[doc = "32-bit(one 32-bit access per sample)"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Memlen32::En
    }
    #[doc = "16-bit (one 16 bit access per sample)"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Memlen32::Dis
    }
}
#[doc = "Field `MEMLEN32` writer - This register configures the size of each word stored to or loaded from memory"]
pub type Memlen32W<'a, REG> = crate::BitWriter<'a, REG, Memlen32>;
impl<'a, REG> Memlen32W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "32-bit(one 32-bit access per sample)"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Memlen32::En)
    }
    #[doc = "16-bit (one 16 bit access per sample)"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Memlen32::Dis)
    }
}
#[doc = "This field configures the number of BCLK periods between a WCLK edge and MSB of the first word in a phase Note: When 0, MSB of the next word will be output in the idle period between LSB of the previous word and the start of the next word. Otherwise logical 0 will be output until the data delay has expired.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Datadly {
    #[doc = "255: Max(255) BCLK periods - RJF format"]
    Max = 255,
    #[doc = "2: Two(Min) BCLK periods - RJF format"]
    Two = 2,
    #[doc = "1: One BCLK periods - I2S and DSP formats"]
    One = 1,
    #[doc = "0: Zero BCLK periods - LJF and DSP formats"]
    Zero = 0,
}
impl From<Datadly> for u8 {
    #[inline(always)]
    fn from(variant: Datadly) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Datadly {
    type Ux = u8;
}
impl crate::IsEnum for Datadly {}
#[doc = "Field `DATADLY` reader - This field configures the number of BCLK periods between a WCLK edge and MSB of the first word in a phase Note: When 0, MSB of the next word will be output in the idle period between LSB of the previous word and the start of the next word. Otherwise logical 0 will be output until the data delay has expired."]
pub type DatadlyR = crate::FieldReader<Datadly>;
impl DatadlyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Datadly> {
        match self.bits {
            255 => Some(Datadly::Max),
            2 => Some(Datadly::Two),
            1 => Some(Datadly::One),
            0 => Some(Datadly::Zero),
            _ => None,
        }
    }
    #[doc = "Max(255) BCLK periods - RJF format"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Datadly::Max
    }
    #[doc = "Two(Min) BCLK periods - RJF format"]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == Datadly::Two
    }
    #[doc = "One BCLK periods - I2S and DSP formats"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Datadly::One
    }
    #[doc = "Zero BCLK periods - LJF and DSP formats"]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Datadly::Zero
    }
}
#[doc = "Field `DATADLY` writer - This field configures the number of BCLK periods between a WCLK edge and MSB of the first word in a phase Note: When 0, MSB of the next word will be output in the idle period between LSB of the previous word and the start of the next word. Otherwise logical 0 will be output until the data delay has expired."]
pub type DatadlyW<'a, REG> = crate::FieldWriter<'a, REG, 8, Datadly>;
impl<'a, REG> DatadlyW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Max(255) BCLK periods - RJF format"]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Datadly::Max)
    }
    #[doc = "Two(Min) BCLK periods - RJF format"]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(Datadly::Two)
    }
    #[doc = "One BCLK periods - I2S and DSP formats"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Datadly::One)
    }
    #[doc = "Zero BCLK periods - LJF and DSP formats"]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Datadly::Zero)
    }
}
impl R {
    #[doc = "Bits 0:4 - Number of bits per word (8-24): In single-phase format, this is the exact number of bits per word. In dual-phase format, this is the maximum number of bits per word. Values below 8 and above 24 give undefined behavior. Data written to memory is always aligned to 16 or 24 bits as defined by MEMLEN32. Bit widths that differ from this alignment will either be truncated or zero padded."]
    #[inline(always)]
    pub fn wordlen(&self) -> WordlenR {
        WordlenR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - This field selects between dual-phase or single-phase format"]
    #[inline(always)]
    pub fn dualphase(&self) -> DualphaseR {
        DualphaseR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This field configures the sample edge/ transfer edge of data (and WCLK) on BCLK"]
    #[inline(always)]
    pub fn smpledge(&self) -> SmpledgeR {
        SmpledgeR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This register configures the size of each word stored to or loaded from memory"]
    #[inline(always)]
    pub fn memlen32(&self) -> Memlen32R {
        Memlen32R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - This field configures the number of BCLK periods between a WCLK edge and MSB of the first word in a phase Note: When 0, MSB of the next word will be output in the idle period between LSB of the previous word and the start of the next word. Otherwise logical 0 will be output until the data delay has expired."]
    #[inline(always)]
    pub fn datadly(&self) -> DatadlyR {
        DatadlyR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Number of bits per word (8-24): In single-phase format, this is the exact number of bits per word. In dual-phase format, this is the maximum number of bits per word. Values below 8 and above 24 give undefined behavior. Data written to memory is always aligned to 16 or 24 bits as defined by MEMLEN32. Bit widths that differ from this alignment will either be truncated or zero padded."]
    #[inline(always)]
    #[must_use]
    pub fn wordlen(&mut self) -> WordlenW<FmtcfgSpec> {
        WordlenW::new(self, 0)
    }
    #[doc = "Bit 5 - This field selects between dual-phase or single-phase format"]
    #[inline(always)]
    #[must_use]
    pub fn dualphase(&mut self) -> DualphaseW<FmtcfgSpec> {
        DualphaseW::new(self, 5)
    }
    #[doc = "Bit 6 - This field configures the sample edge/ transfer edge of data (and WCLK) on BCLK"]
    #[inline(always)]
    #[must_use]
    pub fn smpledge(&mut self) -> SmpledgeW<FmtcfgSpec> {
        SmpledgeW::new(self, 6)
    }
    #[doc = "Bit 7 - This register configures the size of each word stored to or loaded from memory"]
    #[inline(always)]
    #[must_use]
    pub fn memlen32(&mut self) -> Memlen32W<FmtcfgSpec> {
        Memlen32W::new(self, 7)
    }
    #[doc = "Bits 8:15 - This field configures the number of BCLK periods between a WCLK edge and MSB of the first word in a phase Note: When 0, MSB of the next word will be output in the idle period between LSB of the previous word and the start of the next word. Otherwise logical 0 will be output until the data delay has expired."]
    #[inline(always)]
    #[must_use]
    pub fn datadly(&mut self) -> DatadlyW<FmtcfgSpec> {
        DatadlyW::new(self, 8)
    }
}
#[doc = "This register configures the serial interface format\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fmtcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fmtcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FmtcfgSpec;
impl crate::RegisterSpec for FmtcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fmtcfg::R`](R) reader structure"]
impl crate::Readable for FmtcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`fmtcfg::W`](W) writer structure"]
impl crate::Writable for FmtcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FMTCFG to value 0x0170"]
impl crate::Resettable for FmtcfgSpec {
    const RESET_VALUE: u32 = 0x0170;
}
