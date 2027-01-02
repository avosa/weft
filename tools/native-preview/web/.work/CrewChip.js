import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createVNode as _createVNode, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  key: 0,
  class: "weft-vstack",
  style: { width: "100%", height: "100%", "justify-content": "center" }
};
const _hoisted_3 = ["src"];
const _hoisted_4 = {
  key: 3,
  class: "weft-zstack",
  style: {
    width: "14px",
    height: "14px",
    background: "var(--weft-color-inkMuted)",
    "border-radius": "var(--weft-radius-pill)",
    padding: "var(--weft-space-fine3)"
  }
};
const _hoisted_5 = {
  key: 4,
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", width: "100%", height: "100%", "justify-content": "center" }
};
const _hoisted_6 = {
  class: "weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    width: "100%",
    "padding-top": "var(--weft-space-fine9)",
    "padding-bottom": "var(--weft-space-hair)",
    background: "var(--weft-color-onMediaPane)"
  }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-onMedia)",
    "font-variant-numeric": "tabular-nums"
  }
};
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "CrewChip",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    name: { type: String, required: true },
    size: { type: String, required: false, default: "M" },
    speaking: { type: Boolean, required: false, default: false },
    mine: { type: Boolean, required: false, default: false },
    hostTint: { type: null, required: true },
    muted: { type: Boolean, required: false, default: false },
    points: { type: String, required: false, default: "" },
    showsName: { type: Boolean, required: false, default: false },
    more: { type: String, required: false, default: "" },
    label: { type: String, required: true },
    rising: { type: Boolean, required: false, default: false },
    hasPicture: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const rose = useWeftLoop("var(--weft-duration-spring)", "once", 0, 0, () => props.rising);
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-crew-chip weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: _normalizeStyle({
          transform: `translate(0px, ${props.rising ? (1 - _unref(rose)) * 40 : 0}px)`,
          opacity: props.rising ? _unref(rose) : 1
        }),
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            "align-items": "flex-start",
            "justify-content": "flex-start",
            width: `${props.size === "XL" ? props.speaking ? 72 : 52 : props.size === "L" ? props.speaking ? 57 : 39 : props.size === "M" ? props.speaking ? 50 : 34 : 24}px`,
            height: `${props.size === "XL" ? props.speaking ? 94 : 68 : props.size === "L" ? props.speaking ? 76 : 52 : props.size === "M" ? props.speaking ? 54 : 36 : 24}px`,
            background: "var(--weft-color-inkBubble)",
            "border-radius": props.size === "S" ? "var(--weft-radius-pill)" : 11,
            border: `${props.speaking || props.mine ? 2 : 1.5}px solid ${props.speaking ? "var(--weft-color-lime)" : props.mine ? "var(--weft-color-onMedia)" : props.hostTint}`
          })
        }, [
          props.more.length === 0 && props.hasPicture ? (_openBlock(), _createElementBlock("div", _hoisted_2, [
            _renderSlot(_ctx.$slots, "picture")
          ])) : props.more.length === 0 ? (_openBlock(), _createElementBlock("img", {
            key: 1,
            class: "weft-image",
            src: props.faceUrl,
            style: { "object-fit": "cover", width: "100%", height: "100%" },
            "aria-hidden": "true"
          }, null, 8, _hoisted_3)) : (_openBlock(), _createElementBlock("span", {
            key: 2,
            class: "weft-text",
            style: _normalizeStyle({
              font: props.size === "S" ? "var(--weft-type-caption)" : "var(--weft-type-callout)",
              "font-weight": 800,
              color: "var(--weft-color-onMedia)",
              width: "100%",
              height: "100%",
              background: "var(--weft-color-inkSoft)",
              "text-align": "center",
              "align-content": "center"
            })
          }, _toDisplayString(props.more), 5)),
          props.muted ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
            _createVNode(Icon, {
              name: "mic-off",
              tint: "var(--weft-color-onMedia)",
              size: 10
            })
          ])) : _createCommentVNode("v-if", true),
          !(props.points.length === 0) ? (_openBlock(), _createElementBlock("div", _hoisted_5, [
            _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("div", _hoisted_6, [
              props.showsName ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(props.name), 1)) : _createCommentVNode("v-if", true),
              _createElementVNode("span", _hoisted_8, _toDisplayString(props.points), 1)
            ])
          ])) : _createCommentVNode("v-if", true)
        ], 4)
      ], 12, _hoisted_1);
    };
  }
});
