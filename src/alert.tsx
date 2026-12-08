import { useState, useEffect } from "react";
import Alert from "react-bootstrap/Alert";
import Form from "react-bootstrap/Form";
import Row from "react-bootstrap/Row";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";

export function TempAlert() {
  const [show, setShow] = useState(true);

  const handle = setTimeout(() => {
    setShow(false);
    clearTimeout(handle);
  }, 3000);
  if (!show) {
    return null
  }
  return (
    <Row>
      <Col>
        <Alert key="success" variant="success">
          MP3 file updated!
        </Alert>
      </Col>
    </Row>
  );
}
export default TempAlert
