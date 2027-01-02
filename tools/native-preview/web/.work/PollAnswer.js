import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: { "align-items": "flex-start", width: "100%", height: "38px" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    padding: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
import { computed } from "vue";
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PollAnswer",
  props: {
    label: { type: String, required: true },
    share: { type: Number, required: true },
    percent: { type: String, required: true },
    chosen: { type: Boolean, required: false, default: false },
    onMedia: { type: Boolean, required: false, default: false },
    won: { type: Boolean, required: false, default: false },
    trailing: { type: String, required: false, default: "" },
    trailingMark: { type: String, required: false, default: "clock" }
  },
  emits: ["pick"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const fill = computed(() => props.won ? "var(--weft-color-limeSoft)" : props.chosen ? "var(--weft-color-accentChosen)" : "var(--weft-color-irisSoft)");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-poll-answer weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("pick")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "100%",
              height: "38px",
              background: props.onMedia ? "var(--weft-color-onMediaFaint)" : "var(--weft-color-surface2)",
              "border-radius": "var(--weft-radius-md)"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: `${props.share * 100}%`,
              height: "38px",
              background: fill.value,
              "border-radius": "var(--weft-radius-md)"
            })
          }, [..._cache[2] || (_cache[2] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("div", _hoisted_3, [
            props.chosen ? (_openBlock(), _createBlock(Icon, {
              key: 0,
              name: "check-circle",
              tint: "var(--weft-color-accent)"
            })) : _createCommentVNode("v-if", true),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                color: props.onMedia ? "var(--weft-color-onMedia)" : "var(--weft-color-fg)",
                "--weft-line-limit": 1
              })
            }, _toDisplayString(props.label), 5),
            _cache[3] || (_cache[3] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            !(props.trailing.length === 0) ? (_openBlock(), _createBlock(Icon, {
              key: 1,
              name: props.trailingMark,
              tint: "var(--weft-color-onMediaMuted)"
            }, null, 8, ["name"])) : _createCommentVNode("v-if", true),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                color: props.onMedia ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-fgMuted)"
              })
            }, _toDisplayString(props.percent), 5)
          ])
        ])
      ], 8, _hoisted_1);
    };
  }
});
