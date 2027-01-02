import { defineComponent as _defineComponent } from "vue";
import { normalizeStyle as _normalizeStyle, createVNode as _createVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
import SheetHead from "./SheetHead.js";
export default _defineComponent({
  __name: "SheetPanel",
  props: {
    said: { type: String, required: true },
    backWord: { type: String, required: true },
    closeWord: { type: String, required: true },
    screen: { type: Number, required: true },
    cap: { type: Number, required: false, default: 0.8 },
    wide: { type: Boolean, required: false, default: false },
    hasBack: { type: Boolean, required: false, default: false },
    scrolls: { type: Boolean, required: false, default: false },
    page: { type: Boolean, required: false, default: false },
    hasFoot: { type: Boolean, required: false, default: false }
  },
  emits: ["back", "close"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-sheet-panel weft-vstack",
        style: _normalizeStyle({
          "align-items": "flex-start",
          gap: "var(--weft-space-none)",
          width: "100%",
          height: props.page ? "100%" : "auto",
          background: props.page ? "var(--weft-color-surface)" : "var(--weft-color-clear)"
        }),
        "aria-label": props.said
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-none)",
            width: "100%",
            "max-height": props.scrolls ? `${props.screen * props.cap}px` : undefined,
            background: "var(--weft-color-surface)",
            "border-radius": `${props.page ? "var(--weft-radius-none)" : "var(--weft-radius-lg)"} ${props.page ? "var(--weft-radius-none)" : "var(--weft-radius-lg)"} 0 0`,
            "justify-content": "center"
          })
        }, [
          _createVNode(SheetHead, {
            said: props.said,
            backWord: props.backWord,
            closeWord: props.closeWord,
            hasBack: props.hasBack,
            page: props.page,
            style: _normalizeStyle({ "padding-top": props.page ? "var(--weft-safe-top)" : 0 }),
            onBack: _cache[0] || (_cache[0] = ($event) => emit("back")),
            onClose: _cache[1] || (_cache[1] = ($event) => emit("close"))
          }, null, 8, ["said", "backWord", "closeWord", "hasBack", "page", "style"]),
          props.page || props.scrolls ? (_openBlock(), _createElementBlock("div", {
            key: 0,
            class: "weft-scroll",
            style: _normalizeStyle({ "padding-bottom": props.page ? "var(--weft-safe-bottom)" : 0 })
          }, [
            _createElementVNode("div", {
              class: "weft-vstack",
              style: _normalizeStyle({
                "align-items": "flex-start",
                gap: props.wide ? "var(--weft-space-lg)" : "var(--weft-space-sm)",
                width: "100%",
                "padding-inline": "var(--weft-space-md)",
                "padding-bottom": props.hasFoot && !props.page ? "var(--weft-space-xxl)" : "var(--weft-space-md)"
              })
            }, [
              _renderSlot(_ctx.$slots, "rows"),
              props.page ? (_openBlock(), _createElementBlock("div", {
                key: 0,
                class: "weft-vstack",
                style: _normalizeStyle({ "padding-inline": props.hasFoot ? "var(--weft-space-md)" : 0 })
              }, [
                _renderSlot(_ctx.$slots, "foot")
              ], 4)) : _createCommentVNode("v-if", true)
            ], 4)
          ], 4)) : (_openBlock(), _createElementBlock("div", {
            key: 1,
            class: "weft-vstack",
            style: _normalizeStyle({
              "align-items": "flex-start",
              gap: props.wide ? "var(--weft-space-lg)" : "var(--weft-space-sm)",
              width: "100%",
              "padding-inline": "var(--weft-space-md)",
              "padding-bottom": "var(--weft-space-md)"
            })
          }, [
            _renderSlot(_ctx.$slots, "rows")
          ], 4)),
          !props.page ? (_openBlock(), _createElementBlock("div", {
            key: 2,
            class: "weft-vstack",
            style: _normalizeStyle({
              "padding-inline": props.hasFoot ? "var(--weft-space-md)" : 0,
              "padding-bottom": (props.hasFoot ? "var(--weft-space-md)" : 0) + "var(--weft-safe-bottom)"
            })
          }, [
            _renderSlot(_ctx.$slots, "foot")
          ], 4)) : _createCommentVNode("v-if", true)
        ], 4)
      ], 12, _hoisted_1);
    };
  }
});
