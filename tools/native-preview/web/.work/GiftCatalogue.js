import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["onClick", "aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-fgMuted)" }
};
const WeftGiftArt = { name: "WeftGiftArt", render: () => null };
const Icon = { name: "Icon", render: () => null };
import { useWeftWidth, weftPick } from "./weft-width.ts";
export default _defineComponent({
  __name: "GiftCatalogue",
  props: {
    gifts: { type: Array, required: true },
    chosen: { type: String, required: false, default: "" },
    lockedIds: { type: Array, required: false, default: () => [] }
  },
  emits: ["pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const weftWidth = useWeftWidth();
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-gift-catalogue weft-grid",
        style: _normalizeStyle({
          "--weft-columns": _unref(weftPick)({ compact: 4, expanded: 6 }, _unref(weftWidth)),
          gap: "var(--weft-space-xs)",
          width: "100%"
        })
      }, [
        (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.gifts, (gift) => {
          return _openBlock(), _createElementBlock("button", {
            key: gift.id,
            class: "weft-button",
            type: "button",
            onClick: ($event) => emit("pick", gift.id),
            style: { width: "100%" },
            "aria-label": gift.id
          }, [
            _createElementVNode("div", {
              class: "weft-vstack",
              style: _normalizeStyle({
                gap: "var(--weft-space-xxs)",
                width: "100%",
                "padding-block": "var(--weft-space-snug)",
                background: gift.id === props.chosen ? "var(--weft-color-irisSoft)" : "var(--weft-color-clear)",
                "border-radius": "var(--weft-radius-md)"
              })
            }, [
              _createVNode(WeftGiftArt, {
                gift: gift.id,
                tier: gift.tier,
                chosen: gift.id === props.chosen,
                lockedIds: props.lockedIds
              }, null, 8, ["gift", "tier", "chosen", "lockedIds"]),
              _createElementVNode("span", _hoisted_2, _toDisplayString(gift.id), 1),
              _createElementVNode("div", _hoisted_3, [
                _createVNode(Icon, {
                  name: "coins",
                  tint: "var(--weft-color-fgMuted)"
                }),
                _createElementVNode("span", _hoisted_4, _toDisplayString(gift.coins), 1)
              ])
            ], 4)
          ], 8, _hoisted_1);
        }), 128))
      ], 4);
    };
  }
});
