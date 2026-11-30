import Ajv from "ajv";
import schema from "./action.schema.json" with { type: "json" };

export interface ActionRequest {
  request_id: string;
  capability: string;
  args: Record<string, never>;
  purpose: string;
  schema_version: 1;
}

// Every external value must pass the schema; a TypeScript cast is not validation.
export const validateAction = new Ajv({ allErrors: false }).compile<ActionRequest>(schema);
