// The birthplace search box's keyboard handling and selection (Alpine).
// The options themselves are an HTMX fragment from /birthplaces.
document.addEventListener('alpine:init', () => {
    Alpine.data('birthplaceBox', () => ({
        open: false,
        active: -1,

        options() {
            return Array.from(this.$refs.list.querySelectorAll('[role=option]'));
        },
        highlight() {
            this.options().forEach((option, index) => {
                option.setAttribute('aria-selected', String(index === this.active));
                if (index === this.active) option.scrollIntoView({ block: 'nearest' });
            });
        },
        // Typing again withdraws the previous choice.
        typed() {
            this.$refs.code.value = '';
            this.active = -1;
            this.open = true;
        },
        afterSwap() {
            this.active = -1;
            this.open = this.$refs.input.value.trim() !== '';
        },
        move(step) {
            const count = this.options().length;
            if (count === 0) return;
            this.open = true;
            this.active = (this.active + step + count) % count;
            this.highlight();
        },
        pick(event) {
            if (this.open && this.active >= 0) {
                event.preventDefault();
                this.choose(this.options()[this.active]);
            }
        },
        choose(option) {
            if (!option || !option.dataset.code) return;
            this.$refs.code.value = option.dataset.code;
            this.$refs.input.value = option.dataset.label;
            // Lets a form around the box react to the choice (the hidden input is set by script).
            this.$refs.code.dispatchEvent(new Event('change', { bubbles: true }));
            this.open = false;
            this.active = -1;
        },
    }));
});
