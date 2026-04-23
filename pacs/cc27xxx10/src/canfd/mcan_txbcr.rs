#[doc = "Register `MCAN_TXBCR` reader"]
pub type R = crate::R<McanTxbcrSpec>;
#[doc = "Register `MCAN_TXBCR` writer"]
pub type W = crate::W<McanTxbcrSpec>;
#[doc = "Field `CR0` reader - Cancellation Request 0. Each Tx Buffer has its own Cancellation Request bit. Writing a '1' will set the corresponding Cancellation Request bit; writing a '0' has no impact. This enables the Host to set cancellation requests for multiple Tx Buffers with one write to TXBCR. TXBCR bits are set only for those Tx Buffers configured via TXBC. The bits remain set until the corresponding bit of TXBRP is reset. 0 No cancellation pending 1 Cancellation pending Qualified Write is possible only with CCCR.CCE='0'"]
pub type Cr0R = crate::BitReader;
#[doc = "Field `CR0` writer - Cancellation Request 0. Each Tx Buffer has its own Cancellation Request bit. Writing a '1' will set the corresponding Cancellation Request bit; writing a '0' has no impact. This enables the Host to set cancellation requests for multiple Tx Buffers with one write to TXBCR. TXBCR bits are set only for those Tx Buffers configured via TXBC. The bits remain set until the corresponding bit of TXBRP is reset. 0 No cancellation pending 1 Cancellation pending Qualified Write is possible only with CCCR.CCE='0'"]
pub type Cr0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR1` reader - Cancellation Request 1. See description for bit 0."]
pub type Cr1R = crate::BitReader;
#[doc = "Field `CR1` writer - Cancellation Request 1. See description for bit 0."]
pub type Cr1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR2` reader - Cancellation Request 2. See description for bit 0."]
pub type Cr2R = crate::BitReader;
#[doc = "Field `CR2` writer - Cancellation Request 2. See description for bit 0."]
pub type Cr2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR3` reader - Cancellation Request 3. See description for bit 0."]
pub type Cr3R = crate::BitReader;
#[doc = "Field `CR3` writer - Cancellation Request 3. See description for bit 0."]
pub type Cr3W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR4` reader - Cancellation Request 4. See description for bit 0."]
pub type Cr4R = crate::BitReader;
#[doc = "Field `CR4` writer - Cancellation Request 4. See description for bit 0."]
pub type Cr4W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR5` reader - Cancellation Request 5. See description for bit 0."]
pub type Cr5R = crate::BitReader;
#[doc = "Field `CR5` writer - Cancellation Request 5. See description for bit 0."]
pub type Cr5W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR6` reader - Cancellation Request 6. See description for bit 0."]
pub type Cr6R = crate::BitReader;
#[doc = "Field `CR6` writer - Cancellation Request 6. See description for bit 0."]
pub type Cr6W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR7` reader - Cancellation Request 7. See description for bit 0."]
pub type Cr7R = crate::BitReader;
#[doc = "Field `CR7` writer - Cancellation Request 7. See description for bit 0."]
pub type Cr7W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR8` reader - Cancellation Request 8. See description for bit 0."]
pub type Cr8R = crate::BitReader;
#[doc = "Field `CR8` writer - Cancellation Request 8. See description for bit 0."]
pub type Cr8W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR9` reader - Cancellation Request 9. See description for bit 0."]
pub type Cr9R = crate::BitReader;
#[doc = "Field `CR9` writer - Cancellation Request 9. See description for bit 0."]
pub type Cr9W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR10` reader - Cancellation Request 10. See description for bit 0."]
pub type Cr10R = crate::BitReader;
#[doc = "Field `CR10` writer - Cancellation Request 10. See description for bit 0."]
pub type Cr10W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR11` reader - Cancellation Request 11. See description for bit 0."]
pub type Cr11R = crate::BitReader;
#[doc = "Field `CR11` writer - Cancellation Request 11. See description for bit 0."]
pub type Cr11W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR12` reader - Cancellation Request 12. See description for bit 0."]
pub type Cr12R = crate::BitReader;
#[doc = "Field `CR12` writer - Cancellation Request 12. See description for bit 0."]
pub type Cr12W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR13` reader - Cancellation Request 13. See description for bit 0."]
pub type Cr13R = crate::BitReader;
#[doc = "Field `CR13` writer - Cancellation Request 13. See description for bit 0."]
pub type Cr13W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR14` reader - Cancellation Request 14. See description for bit 0."]
pub type Cr14R = crate::BitReader;
#[doc = "Field `CR14` writer - Cancellation Request 14. See description for bit 0."]
pub type Cr14W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR15` reader - Cancellation Request 15. See description for bit 0."]
pub type Cr15R = crate::BitReader;
#[doc = "Field `CR15` writer - Cancellation Request 15. See description for bit 0."]
pub type Cr15W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR16` reader - Cancellation Request 16. See description for bit 0."]
pub type Cr16R = crate::BitReader;
#[doc = "Field `CR16` writer - Cancellation Request 16. See description for bit 0."]
pub type Cr16W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR17` reader - Cancellation Request 17. See description for bit 0."]
pub type Cr17R = crate::BitReader;
#[doc = "Field `CR17` writer - Cancellation Request 17. See description for bit 0."]
pub type Cr17W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR18` reader - Cancellation Request 18. See description for bit 0."]
pub type Cr18R = crate::BitReader;
#[doc = "Field `CR18` writer - Cancellation Request 18. See description for bit 0."]
pub type Cr18W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR19` reader - Cancellation Request 19. See description for bit 0."]
pub type Cr19R = crate::BitReader;
#[doc = "Field `CR19` writer - Cancellation Request 19. See description for bit 0."]
pub type Cr19W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR20` reader - Cancellation Request 20. See description for bit 0."]
pub type Cr20R = crate::BitReader;
#[doc = "Field `CR20` writer - Cancellation Request 20. See description for bit 0."]
pub type Cr20W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR21` reader - Cancellation Request 21. See description for bit 0."]
pub type Cr21R = crate::BitReader;
#[doc = "Field `CR21` writer - Cancellation Request 21. See description for bit 0."]
pub type Cr21W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR22` reader - Cancellation Request 22. See description for bit 0."]
pub type Cr22R = crate::BitReader;
#[doc = "Field `CR22` writer - Cancellation Request 22. See description for bit 0."]
pub type Cr22W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR23` reader - Cancellation Request 23. See description for bit 0."]
pub type Cr23R = crate::BitReader;
#[doc = "Field `CR23` writer - Cancellation Request 23. See description for bit 0."]
pub type Cr23W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR24` reader - Cancellation Request 24. See description for bit 0."]
pub type Cr24R = crate::BitReader;
#[doc = "Field `CR24` writer - Cancellation Request 24. See description for bit 0."]
pub type Cr24W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR25` reader - Cancellation Request 25. See description for bit 0."]
pub type Cr25R = crate::BitReader;
#[doc = "Field `CR25` writer - Cancellation Request 25. See description for bit 0."]
pub type Cr25W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR26` reader - Cancellation Request 26. See description for bit 0."]
pub type Cr26R = crate::BitReader;
#[doc = "Field `CR26` writer - Cancellation Request 26. See description for bit 0."]
pub type Cr26W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR27` reader - Cancellation Request 27. See description for bit 0."]
pub type Cr27R = crate::BitReader;
#[doc = "Field `CR27` writer - Cancellation Request 27. See description for bit 0."]
pub type Cr27W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR28` reader - Cancellation Request 28. See description for bit 0."]
pub type Cr28R = crate::BitReader;
#[doc = "Field `CR28` writer - Cancellation Request 28. See description for bit 0."]
pub type Cr28W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR29` reader - Cancellation Request 29. See description for bit 0."]
pub type Cr29R = crate::BitReader;
#[doc = "Field `CR29` writer - Cancellation Request 29. See description for bit 0."]
pub type Cr29W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR30` reader - Cancellation Request 30. See description for bit 0."]
pub type Cr30R = crate::BitReader;
#[doc = "Field `CR30` writer - Cancellation Request 30. See description for bit 0."]
pub type Cr30W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CR31` reader - Cancellation Request 31. See description for bit 0."]
pub type Cr31R = crate::BitReader;
#[doc = "Field `CR31` writer - Cancellation Request 31. See description for bit 0."]
pub type Cr31W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Cancellation Request 0. Each Tx Buffer has its own Cancellation Request bit. Writing a '1' will set the corresponding Cancellation Request bit; writing a '0' has no impact. This enables the Host to set cancellation requests for multiple Tx Buffers with one write to TXBCR. TXBCR bits are set only for those Tx Buffers configured via TXBC. The bits remain set until the corresponding bit of TXBRP is reset. 0 No cancellation pending 1 Cancellation pending Qualified Write is possible only with CCCR.CCE='0'"]
    #[inline(always)]
    pub fn cr0(&self) -> Cr0R {
        Cr0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Cancellation Request 1. See description for bit 0."]
    #[inline(always)]
    pub fn cr1(&self) -> Cr1R {
        Cr1R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Cancellation Request 2. See description for bit 0."]
    #[inline(always)]
    pub fn cr2(&self) -> Cr2R {
        Cr2R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Cancellation Request 3. See description for bit 0."]
    #[inline(always)]
    pub fn cr3(&self) -> Cr3R {
        Cr3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Cancellation Request 4. See description for bit 0."]
    #[inline(always)]
    pub fn cr4(&self) -> Cr4R {
        Cr4R::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Cancellation Request 5. See description for bit 0."]
    #[inline(always)]
    pub fn cr5(&self) -> Cr5R {
        Cr5R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Cancellation Request 6. See description for bit 0."]
    #[inline(always)]
    pub fn cr6(&self) -> Cr6R {
        Cr6R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Cancellation Request 7. See description for bit 0."]
    #[inline(always)]
    pub fn cr7(&self) -> Cr7R {
        Cr7R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Cancellation Request 8. See description for bit 0."]
    #[inline(always)]
    pub fn cr8(&self) -> Cr8R {
        Cr8R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Cancellation Request 9. See description for bit 0."]
    #[inline(always)]
    pub fn cr9(&self) -> Cr9R {
        Cr9R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Cancellation Request 10. See description for bit 0."]
    #[inline(always)]
    pub fn cr10(&self) -> Cr10R {
        Cr10R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Cancellation Request 11. See description for bit 0."]
    #[inline(always)]
    pub fn cr11(&self) -> Cr11R {
        Cr11R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Cancellation Request 12. See description for bit 0."]
    #[inline(always)]
    pub fn cr12(&self) -> Cr12R {
        Cr12R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Cancellation Request 13. See description for bit 0."]
    #[inline(always)]
    pub fn cr13(&self) -> Cr13R {
        Cr13R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Cancellation Request 14. See description for bit 0."]
    #[inline(always)]
    pub fn cr14(&self) -> Cr14R {
        Cr14R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Cancellation Request 15. See description for bit 0."]
    #[inline(always)]
    pub fn cr15(&self) -> Cr15R {
        Cr15R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Cancellation Request 16. See description for bit 0."]
    #[inline(always)]
    pub fn cr16(&self) -> Cr16R {
        Cr16R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Cancellation Request 17. See description for bit 0."]
    #[inline(always)]
    pub fn cr17(&self) -> Cr17R {
        Cr17R::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Cancellation Request 18. See description for bit 0."]
    #[inline(always)]
    pub fn cr18(&self) -> Cr18R {
        Cr18R::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Cancellation Request 19. See description for bit 0."]
    #[inline(always)]
    pub fn cr19(&self) -> Cr19R {
        Cr19R::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Cancellation Request 20. See description for bit 0."]
    #[inline(always)]
    pub fn cr20(&self) -> Cr20R {
        Cr20R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Cancellation Request 21. See description for bit 0."]
    #[inline(always)]
    pub fn cr21(&self) -> Cr21R {
        Cr21R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Cancellation Request 22. See description for bit 0."]
    #[inline(always)]
    pub fn cr22(&self) -> Cr22R {
        Cr22R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Cancellation Request 23. See description for bit 0."]
    #[inline(always)]
    pub fn cr23(&self) -> Cr23R {
        Cr23R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Cancellation Request 24. See description for bit 0."]
    #[inline(always)]
    pub fn cr24(&self) -> Cr24R {
        Cr24R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Cancellation Request 25. See description for bit 0."]
    #[inline(always)]
    pub fn cr25(&self) -> Cr25R {
        Cr25R::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Cancellation Request 26. See description for bit 0."]
    #[inline(always)]
    pub fn cr26(&self) -> Cr26R {
        Cr26R::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Cancellation Request 27. See description for bit 0."]
    #[inline(always)]
    pub fn cr27(&self) -> Cr27R {
        Cr27R::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Cancellation Request 28. See description for bit 0."]
    #[inline(always)]
    pub fn cr28(&self) -> Cr28R {
        Cr28R::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Cancellation Request 29. See description for bit 0."]
    #[inline(always)]
    pub fn cr29(&self) -> Cr29R {
        Cr29R::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Cancellation Request 30. See description for bit 0."]
    #[inline(always)]
    pub fn cr30(&self) -> Cr30R {
        Cr30R::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Cancellation Request 31. See description for bit 0."]
    #[inline(always)]
    pub fn cr31(&self) -> Cr31R {
        Cr31R::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Cancellation Request 0. Each Tx Buffer has its own Cancellation Request bit. Writing a '1' will set the corresponding Cancellation Request bit; writing a '0' has no impact. This enables the Host to set cancellation requests for multiple Tx Buffers with one write to TXBCR. TXBCR bits are set only for those Tx Buffers configured via TXBC. The bits remain set until the corresponding bit of TXBRP is reset. 0 No cancellation pending 1 Cancellation pending Qualified Write is possible only with CCCR.CCE='0'"]
    #[inline(always)]
    #[must_use]
    pub fn cr0(&mut self) -> Cr0W<McanTxbcrSpec> {
        Cr0W::new(self, 0)
    }
    #[doc = "Bit 1 - Cancellation Request 1. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr1(&mut self) -> Cr1W<McanTxbcrSpec> {
        Cr1W::new(self, 1)
    }
    #[doc = "Bit 2 - Cancellation Request 2. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr2(&mut self) -> Cr2W<McanTxbcrSpec> {
        Cr2W::new(self, 2)
    }
    #[doc = "Bit 3 - Cancellation Request 3. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr3(&mut self) -> Cr3W<McanTxbcrSpec> {
        Cr3W::new(self, 3)
    }
    #[doc = "Bit 4 - Cancellation Request 4. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr4(&mut self) -> Cr4W<McanTxbcrSpec> {
        Cr4W::new(self, 4)
    }
    #[doc = "Bit 5 - Cancellation Request 5. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr5(&mut self) -> Cr5W<McanTxbcrSpec> {
        Cr5W::new(self, 5)
    }
    #[doc = "Bit 6 - Cancellation Request 6. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr6(&mut self) -> Cr6W<McanTxbcrSpec> {
        Cr6W::new(self, 6)
    }
    #[doc = "Bit 7 - Cancellation Request 7. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr7(&mut self) -> Cr7W<McanTxbcrSpec> {
        Cr7W::new(self, 7)
    }
    #[doc = "Bit 8 - Cancellation Request 8. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr8(&mut self) -> Cr8W<McanTxbcrSpec> {
        Cr8W::new(self, 8)
    }
    #[doc = "Bit 9 - Cancellation Request 9. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr9(&mut self) -> Cr9W<McanTxbcrSpec> {
        Cr9W::new(self, 9)
    }
    #[doc = "Bit 10 - Cancellation Request 10. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr10(&mut self) -> Cr10W<McanTxbcrSpec> {
        Cr10W::new(self, 10)
    }
    #[doc = "Bit 11 - Cancellation Request 11. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr11(&mut self) -> Cr11W<McanTxbcrSpec> {
        Cr11W::new(self, 11)
    }
    #[doc = "Bit 12 - Cancellation Request 12. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr12(&mut self) -> Cr12W<McanTxbcrSpec> {
        Cr12W::new(self, 12)
    }
    #[doc = "Bit 13 - Cancellation Request 13. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr13(&mut self) -> Cr13W<McanTxbcrSpec> {
        Cr13W::new(self, 13)
    }
    #[doc = "Bit 14 - Cancellation Request 14. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr14(&mut self) -> Cr14W<McanTxbcrSpec> {
        Cr14W::new(self, 14)
    }
    #[doc = "Bit 15 - Cancellation Request 15. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr15(&mut self) -> Cr15W<McanTxbcrSpec> {
        Cr15W::new(self, 15)
    }
    #[doc = "Bit 16 - Cancellation Request 16. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr16(&mut self) -> Cr16W<McanTxbcrSpec> {
        Cr16W::new(self, 16)
    }
    #[doc = "Bit 17 - Cancellation Request 17. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr17(&mut self) -> Cr17W<McanTxbcrSpec> {
        Cr17W::new(self, 17)
    }
    #[doc = "Bit 18 - Cancellation Request 18. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr18(&mut self) -> Cr18W<McanTxbcrSpec> {
        Cr18W::new(self, 18)
    }
    #[doc = "Bit 19 - Cancellation Request 19. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr19(&mut self) -> Cr19W<McanTxbcrSpec> {
        Cr19W::new(self, 19)
    }
    #[doc = "Bit 20 - Cancellation Request 20. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr20(&mut self) -> Cr20W<McanTxbcrSpec> {
        Cr20W::new(self, 20)
    }
    #[doc = "Bit 21 - Cancellation Request 21. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr21(&mut self) -> Cr21W<McanTxbcrSpec> {
        Cr21W::new(self, 21)
    }
    #[doc = "Bit 22 - Cancellation Request 22. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr22(&mut self) -> Cr22W<McanTxbcrSpec> {
        Cr22W::new(self, 22)
    }
    #[doc = "Bit 23 - Cancellation Request 23. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr23(&mut self) -> Cr23W<McanTxbcrSpec> {
        Cr23W::new(self, 23)
    }
    #[doc = "Bit 24 - Cancellation Request 24. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr24(&mut self) -> Cr24W<McanTxbcrSpec> {
        Cr24W::new(self, 24)
    }
    #[doc = "Bit 25 - Cancellation Request 25. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr25(&mut self) -> Cr25W<McanTxbcrSpec> {
        Cr25W::new(self, 25)
    }
    #[doc = "Bit 26 - Cancellation Request 26. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr26(&mut self) -> Cr26W<McanTxbcrSpec> {
        Cr26W::new(self, 26)
    }
    #[doc = "Bit 27 - Cancellation Request 27. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr27(&mut self) -> Cr27W<McanTxbcrSpec> {
        Cr27W::new(self, 27)
    }
    #[doc = "Bit 28 - Cancellation Request 28. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr28(&mut self) -> Cr28W<McanTxbcrSpec> {
        Cr28W::new(self, 28)
    }
    #[doc = "Bit 29 - Cancellation Request 29. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr29(&mut self) -> Cr29W<McanTxbcrSpec> {
        Cr29W::new(self, 29)
    }
    #[doc = "Bit 30 - Cancellation Request 30. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr30(&mut self) -> Cr30W<McanTxbcrSpec> {
        Cr30W::new(self, 30)
    }
    #[doc = "Bit 31 - Cancellation Request 31. See description for bit 0."]
    #[inline(always)]
    #[must_use]
    pub fn cr31(&mut self) -> Cr31W<McanTxbcrSpec> {
        Cr31W::new(self, 31)
    }
}
#[doc = "MCAN Tx Buffer Cancellation Request\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcan_txbcr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcan_txbcr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanTxbcrSpec;
impl crate::RegisterSpec for McanTxbcrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_txbcr::R`](R) reader structure"]
impl crate::Readable for McanTxbcrSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_txbcr::W`](W) writer structure"]
impl crate::Writable for McanTxbcrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCAN_TXBCR to value 0"]
impl crate::Resettable for McanTxbcrSpec {
    const RESET_VALUE: u32 = 0;
}
