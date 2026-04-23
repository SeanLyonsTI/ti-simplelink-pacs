#[doc = "Register `CTL2` reader"]
pub type R = crate::R<Ctl2Spec>;
#[doc = "Register `CTL2` writer"]
pub type W = crate::W<Ctl2Spec>;
#[doc = "Data read-back format. Data is always stored in binary unsigned format.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Df {
    #[doc = "1: Digital result reads Signed Binary. (2s complement), left aligned."]
    Signed = 1,
    #[doc = "0: Digital result reads as Binary Unsigned."]
    Unsigned = 0,
}
impl From<Df> for bool {
    #[inline(always)]
    fn from(variant: Df) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DF` reader - Data read-back format. Data is always stored in binary unsigned format."]
pub type DfR = crate::BitReader<Df>;
impl DfR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Df {
        match self.bits {
            true => Df::Signed,
            false => Df::Unsigned,
        }
    }
    #[doc = "Digital result reads Signed Binary. (2s complement), left aligned."]
    #[inline(always)]
    pub fn is_signed(&self) -> bool {
        *self == Df::Signed
    }
    #[doc = "Digital result reads as Binary Unsigned."]
    #[inline(always)]
    pub fn is_unsigned(&self) -> bool {
        *self == Df::Unsigned
    }
}
#[doc = "Field `DF` writer - Data read-back format. Data is always stored in binary unsigned format."]
pub type DfW<'a, REG> = crate::BitWriter<'a, REG, Df>;
impl<'a, REG> DfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Digital result reads Signed Binary. (2s complement), left aligned."]
    #[inline(always)]
    pub fn signed(self) -> &'a mut crate::W<REG> {
        self.variant(Df::Signed)
    }
    #[doc = "Digital result reads as Binary Unsigned."]
    #[inline(always)]
    pub fn unsigned(self) -> &'a mut crate::W<REG> {
        self.variant(Df::Unsigned)
    }
}
#[doc = "Resolution. These bits define the resolutoin of ADC conversion result. Note : A value of 3 defaults to 12-bits resolution.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Res {
    #[doc = "2: 8-bits resolution"]
    Bit8 = 2,
    #[doc = "1: 10-bits resolution"]
    Bit10 = 1,
    #[doc = "0: 12-bits resolution"]
    Bit12 = 0,
}
impl From<Res> for u8 {
    #[inline(always)]
    fn from(variant: Res) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Res {
    type Ux = u8;
}
impl crate::IsEnum for Res {}
#[doc = "Field `RES` reader - Resolution. These bits define the resolutoin of ADC conversion result. Note : A value of 3 defaults to 12-bits resolution."]
pub type ResR = crate::FieldReader<Res>;
impl ResR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Res> {
        match self.bits {
            2 => Some(Res::Bit8),
            1 => Some(Res::Bit10),
            0 => Some(Res::Bit12),
            _ => None,
        }
    }
    #[doc = "8-bits resolution"]
    #[inline(always)]
    pub fn is_bit_8(&self) -> bool {
        *self == Res::Bit8
    }
    #[doc = "10-bits resolution"]
    #[inline(always)]
    pub fn is_bit_10(&self) -> bool {
        *self == Res::Bit10
    }
    #[doc = "12-bits resolution"]
    #[inline(always)]
    pub fn is_bit_12(&self) -> bool {
        *self == Res::Bit12
    }
}
#[doc = "Field `RES` writer - Resolution. These bits define the resolutoin of ADC conversion result. Note : A value of 3 defaults to 12-bits resolution."]
pub type ResW<'a, REG> = crate::FieldWriter<'a, REG, 2, Res>;
impl<'a, REG> ResW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "8-bits resolution"]
    #[inline(always)]
    pub fn bit_8(self) -> &'a mut crate::W<REG> {
        self.variant(Res::Bit8)
    }
    #[doc = "10-bits resolution"]
    #[inline(always)]
    pub fn bit_10(self) -> &'a mut crate::W<REG> {
        self.variant(Res::Bit10)
    }
    #[doc = "12-bits resolution"]
    #[inline(always)]
    pub fn bit_12(self) -> &'a mut crate::W<REG> {
        self.variant(Res::Bit12)
    }
}
#[doc = "Enable DMA trigger for data transfer. Note: DMAEN bit is cleared by hardware based on DMA done signal at the end of data transfer. Software has to re-enable DMAEN bit for ADC to generate DMA triggers.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmaen {
    #[doc = "1: DMA trigger enabled"]
    En = 1,
    #[doc = "0: DMA trigger not enabled"]
    Dis = 0,
}
impl From<Dmaen> for bool {
    #[inline(always)]
    fn from(variant: Dmaen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAEN` reader - Enable DMA trigger for data transfer. Note: DMAEN bit is cleared by hardware based on DMA done signal at the end of data transfer. Software has to re-enable DMAEN bit for ADC to generate DMA triggers."]
pub type DmaenR = crate::BitReader<Dmaen>;
impl DmaenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmaen {
        match self.bits {
            true => Dmaen::En,
            false => Dmaen::Dis,
        }
    }
    #[doc = "DMA trigger enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dmaen::En
    }
    #[doc = "DMA trigger not enabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dmaen::Dis
    }
}
#[doc = "Field `DMAEN` writer - Enable DMA trigger for data transfer. Note: DMAEN bit is cleared by hardware based on DMA done signal at the end of data transfer. Software has to re-enable DMAEN bit for ADC to generate DMA triggers."]
pub type DmaenW<'a, REG> = crate::BitWriter<'a, REG, Dmaen>;
impl<'a, REG> DmaenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "DMA trigger enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaen::En)
    }
    #[doc = "DMA trigger not enabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaen::Dis)
    }
}
#[doc = "Enable FIFO based operation\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fifoen {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Fifoen> for bool {
    #[inline(always)]
    fn from(variant: Fifoen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FIFOEN` reader - Enable FIFO based operation"]
pub type FifoenR = crate::BitReader<Fifoen>;
impl FifoenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fifoen {
        match self.bits {
            true => Fifoen::En,
            false => Fifoen::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Fifoen::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Fifoen::Dis
    }
}
#[doc = "Field `FIFOEN` writer - Enable FIFO based operation"]
pub type FifoenW<'a, REG> = crate::BitWriter<'a, REG, Fifoen>;
impl<'a, REG> FifoenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoen::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Fifoen::Dis)
    }
}
#[doc = "Sequencer start address. These bits select which MEMCTLx is used for single conversion or as first MEMCTL for sequence mode. The value of STARTADD is 0x00 to 0x17, corresponding to MEMRES0 to MEMRES23.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Startadd {
    #[doc = "3: MEMCTL3 is selected as start address of a sequence or for a single conversion."]
    Addr03 = 3,
    #[doc = "2: MEMCTL2 is selected as start address of a sequence or for a single conversion."]
    Addr02 = 2,
    #[doc = "1: MEMCTL1 is selected as start address of a sequence or for a single conversion."]
    Addr01 = 1,
    #[doc = "0: MEMCTL0 is selected as start address of a sequence or for a single conversion."]
    Addr00 = 0,
}
impl From<Startadd> for u8 {
    #[inline(always)]
    fn from(variant: Startadd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Startadd {
    type Ux = u8;
}
impl crate::IsEnum for Startadd {}
#[doc = "Field `STARTADD` reader - Sequencer start address. These bits select which MEMCTLx is used for single conversion or as first MEMCTL for sequence mode. The value of STARTADD is 0x00 to 0x17, corresponding to MEMRES0 to MEMRES23."]
pub type StartaddR = crate::FieldReader<Startadd>;
impl StartaddR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Startadd> {
        match self.bits {
            3 => Some(Startadd::Addr03),
            2 => Some(Startadd::Addr02),
            1 => Some(Startadd::Addr01),
            0 => Some(Startadd::Addr00),
            _ => None,
        }
    }
    #[doc = "MEMCTL3 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn is_addr_03(&self) -> bool {
        *self == Startadd::Addr03
    }
    #[doc = "MEMCTL2 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn is_addr_02(&self) -> bool {
        *self == Startadd::Addr02
    }
    #[doc = "MEMCTL1 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn is_addr_01(&self) -> bool {
        *self == Startadd::Addr01
    }
    #[doc = "MEMCTL0 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn is_addr_00(&self) -> bool {
        *self == Startadd::Addr00
    }
}
#[doc = "Field `STARTADD` writer - Sequencer start address. These bits select which MEMCTLx is used for single conversion or as first MEMCTL for sequence mode. The value of STARTADD is 0x00 to 0x17, corresponding to MEMRES0 to MEMRES23."]
pub type StartaddW<'a, REG> = crate::FieldWriter<'a, REG, 5, Startadd>;
impl<'a, REG> StartaddW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MEMCTL3 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn addr_03(self) -> &'a mut crate::W<REG> {
        self.variant(Startadd::Addr03)
    }
    #[doc = "MEMCTL2 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn addr_02(self) -> &'a mut crate::W<REG> {
        self.variant(Startadd::Addr02)
    }
    #[doc = "MEMCTL1 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn addr_01(self) -> &'a mut crate::W<REG> {
        self.variant(Startadd::Addr01)
    }
    #[doc = "MEMCTL0 is selected as start address of a sequence or for a single conversion."]
    #[inline(always)]
    pub fn addr_00(self) -> &'a mut crate::W<REG> {
        self.variant(Startadd::Addr00)
    }
}
#[doc = "Sequence end address. These bits select which MEMCTLx is the last one for the sequence mode. The value of ENDADD is 0x00 to 0x03 corresponding to MEMRES0 to MEMRES3.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Endadd {
    #[doc = "3: MEMCTL3 is selected as end address of sequence."]
    Addr03 = 3,
    #[doc = "2: MEMCTL2 is selected as end address of sequence."]
    Addr02 = 2,
    #[doc = "1: MEMCTL1 is selected as end address of sequence."]
    Addr01 = 1,
    #[doc = "0: MEMCTL0 is selected as end address of sequence."]
    Addr00 = 0,
}
impl From<Endadd> for u8 {
    #[inline(always)]
    fn from(variant: Endadd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Endadd {
    type Ux = u8;
}
impl crate::IsEnum for Endadd {}
#[doc = "Field `ENDADD` reader - Sequence end address. These bits select which MEMCTLx is the last one for the sequence mode. The value of ENDADD is 0x00 to 0x03 corresponding to MEMRES0 to MEMRES3."]
pub type EndaddR = crate::FieldReader<Endadd>;
impl EndaddR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Endadd> {
        match self.bits {
            3 => Some(Endadd::Addr03),
            2 => Some(Endadd::Addr02),
            1 => Some(Endadd::Addr01),
            0 => Some(Endadd::Addr00),
            _ => None,
        }
    }
    #[doc = "MEMCTL3 is selected as end address of sequence."]
    #[inline(always)]
    pub fn is_addr_03(&self) -> bool {
        *self == Endadd::Addr03
    }
    #[doc = "MEMCTL2 is selected as end address of sequence."]
    #[inline(always)]
    pub fn is_addr_02(&self) -> bool {
        *self == Endadd::Addr02
    }
    #[doc = "MEMCTL1 is selected as end address of sequence."]
    #[inline(always)]
    pub fn is_addr_01(&self) -> bool {
        *self == Endadd::Addr01
    }
    #[doc = "MEMCTL0 is selected as end address of sequence."]
    #[inline(always)]
    pub fn is_addr_00(&self) -> bool {
        *self == Endadd::Addr00
    }
}
#[doc = "Field `ENDADD` writer - Sequence end address. These bits select which MEMCTLx is the last one for the sequence mode. The value of ENDADD is 0x00 to 0x03 corresponding to MEMRES0 to MEMRES3."]
pub type EndaddW<'a, REG> = crate::FieldWriter<'a, REG, 5, Endadd>;
impl<'a, REG> EndaddW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MEMCTL3 is selected as end address of sequence."]
    #[inline(always)]
    pub fn addr_03(self) -> &'a mut crate::W<REG> {
        self.variant(Endadd::Addr03)
    }
    #[doc = "MEMCTL2 is selected as end address of sequence."]
    #[inline(always)]
    pub fn addr_02(self) -> &'a mut crate::W<REG> {
        self.variant(Endadd::Addr02)
    }
    #[doc = "MEMCTL1 is selected as end address of sequence."]
    #[inline(always)]
    pub fn addr_01(self) -> &'a mut crate::W<REG> {
        self.variant(Endadd::Addr01)
    }
    #[doc = "MEMCTL0 is selected as end address of sequence."]
    #[inline(always)]
    pub fn addr_00(self) -> &'a mut crate::W<REG> {
        self.variant(Endadd::Addr00)
    }
}
impl R {
    #[doc = "Bit 0 - Data read-back format. Data is always stored in binary unsigned format."]
    #[inline(always)]
    pub fn df(&self) -> DfR {
        DfR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Resolution. These bits define the resolutoin of ADC conversion result. Note : A value of 3 defaults to 12-bits resolution."]
    #[inline(always)]
    pub fn res(&self) -> ResR {
        ResR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 8 - Enable DMA trigger for data transfer. Note: DMAEN bit is cleared by hardware based on DMA done signal at the end of data transfer. Software has to re-enable DMAEN bit for ADC to generate DMA triggers."]
    #[inline(always)]
    pub fn dmaen(&self) -> DmaenR {
        DmaenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 10 - Enable FIFO based operation"]
    #[inline(always)]
    pub fn fifoen(&self) -> FifoenR {
        FifoenR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 16:20 - Sequencer start address. These bits select which MEMCTLx is used for single conversion or as first MEMCTL for sequence mode. The value of STARTADD is 0x00 to 0x17, corresponding to MEMRES0 to MEMRES23."]
    #[inline(always)]
    pub fn startadd(&self) -> StartaddR {
        StartaddR::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:28 - Sequence end address. These bits select which MEMCTLx is the last one for the sequence mode. The value of ENDADD is 0x00 to 0x03 corresponding to MEMRES0 to MEMRES3."]
    #[inline(always)]
    pub fn endadd(&self) -> EndaddR {
        EndaddR::new(((self.bits >> 24) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Data read-back format. Data is always stored in binary unsigned format."]
    #[inline(always)]
    #[must_use]
    pub fn df(&mut self) -> DfW<Ctl2Spec> {
        DfW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Resolution. These bits define the resolutoin of ADC conversion result. Note : A value of 3 defaults to 12-bits resolution."]
    #[inline(always)]
    #[must_use]
    pub fn res(&mut self) -> ResW<Ctl2Spec> {
        ResW::new(self, 1)
    }
    #[doc = "Bit 8 - Enable DMA trigger for data transfer. Note: DMAEN bit is cleared by hardware based on DMA done signal at the end of data transfer. Software has to re-enable DMAEN bit for ADC to generate DMA triggers."]
    #[inline(always)]
    #[must_use]
    pub fn dmaen(&mut self) -> DmaenW<Ctl2Spec> {
        DmaenW::new(self, 8)
    }
    #[doc = "Bit 10 - Enable FIFO based operation"]
    #[inline(always)]
    #[must_use]
    pub fn fifoen(&mut self) -> FifoenW<Ctl2Spec> {
        FifoenW::new(self, 10)
    }
    #[doc = "Bits 16:20 - Sequencer start address. These bits select which MEMCTLx is used for single conversion or as first MEMCTL for sequence mode. The value of STARTADD is 0x00 to 0x17, corresponding to MEMRES0 to MEMRES23."]
    #[inline(always)]
    #[must_use]
    pub fn startadd(&mut self) -> StartaddW<Ctl2Spec> {
        StartaddW::new(self, 16)
    }
    #[doc = "Bits 24:28 - Sequence end address. These bits select which MEMCTLx is the last one for the sequence mode. The value of ENDADD is 0x00 to 0x03 corresponding to MEMRES0 to MEMRES3."]
    #[inline(always)]
    #[must_use]
    pub fn endadd(&mut self) -> EndaddW<Ctl2Spec> {
        EndaddW::new(self, 24)
    }
}
#[doc = "Control Register 2\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ctl2::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ctl2::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl2Spec;
impl crate::RegisterSpec for Ctl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl2::R`](R) reader structure"]
impl crate::Readable for Ctl2Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl2::W`](W) writer structure"]
impl crate::Writable for Ctl2Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CTL2 to value 0"]
impl crate::Resettable for Ctl2Spec {
    const RESET_VALUE: u32 = 0;
}
