import { useState, useEffect } from "react";
import Alert from "react-bootstrap/Alert";
import Form from "react-bootstrap/Form";
import Row from "react-bootstrap/Row";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";

type TempAlertProps = {
  message: string;
  variant: string;
  timeout: number;
  show: boolean;
};
const DEFAULT_PROPS: TempAlertProps = {
  message: "",
  variant: "info",
  timeout: 3000,
  show: false,
};

export function TempAlert({
  message,
  variant,
  timeout,
  show,
}: TempAlertProps = DEFAULT_PROPS) {
  const [display, setDisplay] = useState(show);
  useEffect(() => {
    const handle = setTimeout(() => {
      setDisplay(false);
      clearTimeout(handle);
    }, timeout);
    console.log({ display, show, handle, timeout, variant, message });
    setDisplay(show);
  }, [message, variant, timeout, show, display]);
  if (!display) {
    return null;
  }

  return (
    <Row>
      <Col>
        <Alert variant={variant}>{message}</Alert>
      </Col>
    </Row>
  );
}
export default TempAlert;
