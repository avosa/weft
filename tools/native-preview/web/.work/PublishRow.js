import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-xxs)", "align-items": "flex-start", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-zstack",
  style: { "align-items": "flex-start", width: "100%" }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PublishRow",
  props: {
    label: { type: String, required: true },
    a11yLabel: { type: String, required: true },
    dismissWord: { type: String, required: true },
    share: { type: Number, required: false, default: 0 },
    waiting: { type: Boolean, required: false, default: false },
    done: { type: Boolean, required: false, default: false },
    failed: { type: Boolean, required: false, default: false },
    actionWord: { type: String, required: false, default: "" }
  },
  emits: ["act", "dismiss"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-publish-row weft-hstack",
        style: {
          gap: "var(--weft-space-sm)",
          "padding-inline-start": "var(--weft-space-sm)",
          "padding-inline-end": "var(--weft-space-xs)",
          "padding-block": "var(--weft-space-xs)",
          width: "100%",
          "justify-content": "center"
        },
        "aria-label": props.a11yLabel
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "34px",
            flex: "none",
            height: "34px",
            background: props.failed ? "var(--weft-color-dangerSoft)" : props.done ? "var(--weft-color-successSubtle)" : "var(--weft-color-irisSoft)",
            "border-radius": "var(--weft-radius-md)"
          })
        }, [
          _renderSlot(_ctx.$slots, "still")
        ], 4),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-footnote)",
              "font-weight": 600,
              color: props.failed ? "var(--weft-color-danger)" : "var(--weft-color-fg)",
              "--weft-line-limit": 1
            })
          }, _toDisplayString(props.label), 5),
          !props.waiting && !props.done && !props.failed ? (_openBlock(), _createElementBlock("div", _hoisted_3, [
            _cache[3] || (_cache[3] = _createElementVNode("div", {
              class: "weft-zstack",
              style: {
                width: "100%",
                height: "4px",
                background: "var(--weft-color-surface2)",
                "border-radius": "var(--weft-radius-pill)"
              }
            }, [
              _createElementVNode("div", { class: "weft-spacer" })
            ], -1)),
            _createElementVNode("div", {
              class: "weft-zstack",
              style: _normalizeStyle({
                width: `${props.share * 100}%`,
                height: "4px",
                background: "var(--weft-color-accent)",
                "border-radius": "var(--weft-radius-pill)"
              })
            }, [..._cache[2] || (_cache[2] = [
              _createElementVNode("div", { class: "weft-spacer" }, null, -1)
            ])], 4)
          ])) : _createCommentVNode("v-if", true)
        ]),
        !(props.actionWord.length === 0) ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("act")),
          "aria-label": props.actionWord
        }, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-caption)",
              "font-weight": 700,
              color: props.failed ? "var(--weft-color-danger)" : "var(--weft-color-irisDeep)"
            })
          }, _toDisplayString(props.actionWord), 5)
        ], 8, _hoisted_4)) : _createCommentVNode("v-if", true),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("dismiss")),
          "aria-label": props.dismissWord
        }, [
          _createVNode(Icon, {
            name: "x",
            tint: "var(--weft-color-fgSubtle)",
            size: 13
          })
        ], 8, _hoisted_5)
      ], 8, _hoisted_1);
    };
  }
});
